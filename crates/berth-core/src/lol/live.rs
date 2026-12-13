//! The live half of the League client and game APIs: gameflow phase, queue /
//! champion select, champion catalog lookup, and the local live game endpoint
//! on port 2999.
//!
//! Pure parsers only; the app handles HTTP and timers.

use std::collections::HashMap;

use serde_json::Value;

use super::{InGame, QueueState};

/// Current gameflow phase (`"None"`, `"Matchmaking"`, `"ChampSelect"`, `"InProgress"`, …).
pub const PHASE_PATH: &str = "/lol-gameflow/v1/gameflow-phase";
/// Current gameflow session, carrying `gameData.queue.id`.
pub const SESSION_PATH: &str = "/lol-gameflow/v1/session";
/// Matchmaking search state (`timeInQueue`, `estimatedQueueTime`).
pub const SEARCH_PATH: &str = "/lol-matchmaking/v1/search";
/// Current lobby, carrying `gameConfig.queueId` and preferred roles.
pub const LOBBY_PATH: &str = "/lol-lobby/v2/lobby";
/// Live game data served by the running game client on `127.0.0.1:2999`.
pub const LIVE_DATA_PATH: &str = "/liveclientdata/allgamedata";
/// Loopback HTTPS port of the Live Client Data API.
pub const LIVE_PORT: u16 = 2999;

const MAX_NAME: usize = 64;
const RAW_CHAMPION_PREFIX: &str = "game_character_displayname_";
const VALID_ROLES: [&str; 6] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "UTILITY", "FILL"];

/// Coarse gameflow phase the widget reacts to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    /// Out of queue and out of game (`None`, `Lobby`, unknown).
    #[default]
    Idle,
    /// Searching for a match or ready check (`Matchmaking`, `ReadyCheck`).
    Queue,
    /// Champion select (`ChampSelect`).
    ChampSelect,
    /// Loading screen, live game, or reconnecting (`GameStart`, `InProgress`, `Reconnect`).
    InGame,
    /// Post-game lobby (`WaitingForStats`, `PreEndOfGame`, `EndOfGame`).
    Ended,
}

/// Timing and queue id read from `/lol-matchmaking/v1/search`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchInfo {
    /// Queue id, when present.
    pub queue_id: Option<u32>,
    /// Seconds spent in queue.
    pub elapsed_s: u32,
    /// Estimated queue time in seconds, when positive.
    pub estimated_s: Option<u32>,
}

/// Queue id and preferred positions read from `/lol-lobby/v2/lobby`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LobbyInfo {
    /// Queue id, when present.
    pub queue_id: Option<u32>,
    /// Preferred roles (`TOP`, `JUNGLE`, `MIDDLE`, `BOTTOM`, `UTILITY`, `FILL`), at most 2.
    pub roles: Vec<String>,
}

/// Champion names and reverse lookup tables built from `champion-summary.json`,
/// used to resolve live game champion names (including localized names) to ids.
#[derive(Debug, Clone, Default)]
pub struct ChampionCatalog {
    names: HashMap<u32, String>,
    by_alias: HashMap<String, u32>,
    by_name: HashMap<String, u32>,
}

impl ChampionCatalog {
    /// Map of champion id to display name, for [`super::parse_matches`].
    pub fn names(&self) -> &HashMap<u32, String> {
        &self.names
    }

    /// Display name of champion `id`, if known.
    pub fn name(&self, id: u32) -> Option<&str> {
        self.names.get(&id).map(String::as_str)
    }

    /// Resolves a live-game champion to its numeric id, checking `raw_name`
    /// (`game_character_displayname_<Alias>`) first, then `display_name`.
    pub fn id_for(&self, raw_name: Option<&str>, display_name: &str) -> Option<u32> {
        if let Some(raw) = raw_name {
            let trimmed = raw
                .strip_prefix(RAW_CHAMPION_PREFIX)
                .unwrap_or(raw)
                .to_lowercase();
            if let Some(&id) = self.by_alias.get(&trimmed) {
                return Some(id);
            }
        }
        let lower = display_name.trim().to_lowercase();
        self.by_name
            .get(&lower)
            .or_else(|| self.by_alias.get(&lower))
            .copied()
    }
}

fn capped(s: &str) -> String {
    s.chars().take(MAX_NAME).collect()
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)?.as_str().filter(|s| !s.is_empty())
}

fn pos_u32(v: &Value) -> Option<u32> {
    let n = v.as_u64()?;
    u32::try_from(n).ok().filter(|&x| x > 0)
}

fn secs(v: &Value) -> Option<u32> {
    if let Some(n) = v.as_u64() {
        return Some(u32::try_from(n).unwrap_or(u32::MAX));
    }
    let f = v.as_f64().filter(|f| f.is_finite() && *f >= 0.0)?;
    Some(f.floor().min(f64::from(u32::MAX)) as u32)
}

/// Parses `/lol-gameflow/v1/gameflow-phase` (a JSON string).
///
/// # Errors
///
/// When `body` is not a JSON string.
pub fn parse_phase(body: &str) -> Result<Phase, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("not JSON: {e}"))?;
    let s = v.as_str().ok_or("gameflow phase is not a string")?;
    Ok(match s {
        "Matchmaking" | "ReadyCheck" => Phase::Queue,
        "ChampSelect" => Phase::ChampSelect,
        "GameStart" | "InProgress" | "Reconnect" => Phase::InGame,
        "WaitingForStats" | "PreEndOfGame" | "EndOfGame" => Phase::Ended,
        _ => Phase::Idle,
    })
}

/// Parses `gameData.queue.id` from `/lol-gameflow/v1/session`.
pub fn parse_session_queue(body: &str) -> Option<u32> {
    let v: Value = serde_json::from_str(body).ok()?;
    pos_u32(v.get("gameData")?.get("queue")?.get("id")?)
}

/// Parses `/lol-matchmaking/v1/search`.
pub fn parse_search(body: &str) -> Option<SearchInfo> {
    let v: Value = serde_json::from_str(body).ok()?;
    let elapsed_s = secs(v.get("timeInQueue")?)?;
    let estimated_s = v
        .get("estimatedQueueTime")
        .and_then(secs)
        .filter(|&s| s > 0);
    let queue_id = v.get("queueId").and_then(pos_u32);
    Some(SearchInfo {
        queue_id,
        elapsed_s,
        estimated_s,
    })
}

/// Parses `/lol-lobby/v2/lobby` for queue id and preferred positions.
pub fn parse_lobby(body: &str) -> Option<LobbyInfo> {
    let v: Value = serde_json::from_str(body).ok()?;
    let queue_id = v
        .get("gameConfig")
        .and_then(|c| c.get("queueId"))
        .and_then(pos_u32);
    let mut roles = Vec::new();
    if let Some(member) = v.get("localMember") {
        for key in ["firstPositionPreference", "secondPositionPreference"] {
            if let Some(raw) = text(member, key) {
                let upper = raw.to_uppercase();
                if VALID_ROLES.contains(&upper.as_str()) && !roles.contains(&upper) {
                    roles.push(upper);
                }
            }
        }
    }
    Some(LobbyInfo { queue_id, roles })
}

/// Combines session, search, and lobby answers into the published [`QueueState`].
pub fn build_queue(
    champ_select: bool,
    session_queue: Option<u32>,
    search: Option<SearchInfo>,
    lobby: Option<LobbyInfo>,
) -> QueueState {
    let queue_id = session_queue
        .or_else(|| search.as_ref().and_then(|s| s.queue_id))
        .or_else(|| lobby.as_ref().and_then(|l| l.queue_id));
    let (elapsed_s, estimated_s) = if champ_select {
        (None, None)
    } else {
        match search {
            Some(s) => (Some(s.elapsed_s), s.estimated_s),
            None => (None, None),
        }
    };
    let roles = lobby.map_or_else(Vec::new, |l| l.roles);
    QueueState {
        queue_id,
        champ_select,
        elapsed_s,
        estimated_s,
        roles,
    }
}

/// Parses `champion-summary.json` into a [`ChampionCatalog`].
///
/// # Errors
///
/// When `body` is not a JSON array or has no champion with a positive id.
pub fn parse_champion_catalog(body: &str) -> Result<ChampionCatalog, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("not JSON: {e}"))?;
    let list = v.as_array().ok_or("champion list is not an array")?;
    let mut catalog = ChampionCatalog::default();
    for c in list {
        let Some(id) = c
            .get("id")
            .and_then(Value::as_i64)
            .and_then(|i| u32::try_from(i).ok())
            .filter(|&i| i > 0)
        else {
            continue;
        };
        let Some(name) = text(c, "name") else {
            continue;
        };
        let name = capped(name);
        catalog.by_name.insert(name.to_lowercase(), id);
        if let Some(alias) = text(c, "alias") {
            catalog.by_alias.insert(alias.to_lowercase(), id);
        }
        catalog.names.insert(id, name);
    }
    if catalog.names.is_empty() {
        return Err("no champion in the list".into());
    }
    Ok(catalog)
}

fn same_id(a: Option<&str>, b: Option<&str>) -> bool {
    matches!((a, b), (Some(x), Some(y)) if x.eq_ignore_ascii_case(y))
}

fn find_active_player<'a>(active: &Value, all: &'a [Value]) -> Option<&'a Value> {
    if active.get("error").is_some() {
        return None;
    }
    let riot_id = text(active, "riotId");
    let game_name = text(active, "riotIdGameName");
    let tag_line = text(active, "riotIdTagLine");
    let combined = match (game_name, tag_line) {
        (Some(g), Some(t)) => Some(format!("{g}#{t}")),
        _ => None,
    };
    let summoner = text(active, "summonerName");
    if riot_id.is_none() && combined.is_none() && summoner.is_none() && game_name.is_none() {
        return None;
    }
    all.iter()
        .find(|p| {
            same_id(riot_id, text(p, "riotId"))
                || same_id(combined.as_deref(), text(p, "riotId"))
                || same_id(summoner, text(p, "summonerName"))
                || same_id(riot_id, text(p, "summonerName"))
        })
        .or_else(|| {
            let g = game_name?;
            let mut hits = all
                .iter()
                .filter(|p| same_id(Some(g), text(p, "riotIdGameName")));
            let first = hits.next()?;
            hits.next().is_none().then_some(first)
        })
}

fn u32_field(v: &Value, key: &str) -> u32 {
    v.get(key)
        .and_then(Value::as_u64)
        .map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX))
}

fn live_items(player: &Value) -> Vec<u32> {
    let Some(list) = player.get("items").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut slotted: Vec<(u32, u32)> = list
        .iter()
        .enumerate()
        .filter_map(|(idx, item)| {
            let id = item.get("itemID").and_then(pos_u32)?;
            let slot = item
                .get("slot")
                .and_then(Value::as_u64)
                .and_then(|s| u32::try_from(s).ok())
                .unwrap_or(idx as u32);
            (slot < 6).then_some((slot, id))
        })
        .collect();
    slotted.sort_by_key(|&(slot, _)| slot);
    slotted.into_iter().take(6).map(|(_, id)| id).collect()
}

/// Parses `https://127.0.0.1:2999/liveclientdata/allgamedata`.
///
/// Returns `Ok(None)` when there is no active player (spectator mode or replay),
/// so the widget stays on the profile.
///
/// # Errors
///
/// When `body` is not a JSON object or lacks `allPlayers` / `gameData`.
pub fn parse_live_game(
    body: &str,
    queue_id: Option<u32>,
    catalog: &ChampionCatalog,
) -> Result<Option<InGame>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("not JSON: {e}"))?;
    let active = v
        .get("activePlayer")
        .ok_or("live data without activePlayer")?;
    let players = v
        .get("allPlayers")
        .and_then(Value::as_array)
        .ok_or("live data without allPlayers")?;
    let game_data = v.get("gameData").ok_or("live data without gameData")?;

    let Some(me) = find_active_player(active, players) else {
        return Ok(None);
    };
    let champion = text(me, "championName")
        .map(capped)
        .ok_or("active player without championName")?;
    let champion_id = catalog.id_for(text(me, "rawChampionName"), &champion);
    let my_team = text(me, "team").unwrap_or("ORDER");
    let (mut ally_kills, mut enemy_kills) = (0u32, 0u32);
    for p in players {
        let kills = p.get("scores").map_or(0, |s| u32_field(s, "kills"));
        if text(p, "team") == Some(my_team) {
            ally_kills = ally_kills.saturating_add(kills);
        } else {
            enemy_kills = enemy_kills.saturating_add(kills);
        }
    }
    let scores = me.get("scores").unwrap_or(&Value::Null);
    let vision = scores
        .get("wardScore")
        .and_then(Value::as_f64)
        .filter(|f| f.is_finite() && *f >= 0.0)
        .map_or(0, |f| f.round().min(f64::from(u32::MAX)) as u32);
    let game_time_s = game_data.get("gameTime").and_then(secs).unwrap_or(0);
    let game_mode = text(game_data, "gameMode").map(capped);
    let level = u32_field(active, "level").max(u32_field(me, "level"));

    Ok(Some(InGame {
        champion_id,
        champion,
        queue_id,
        game_mode,
        game_time_s,
        level,
        kills: u32_field(scores, "kills"),
        deaths: u32_field(scores, "deaths"),
        assists: u32_field(scores, "assists"),
        cs: u32_field(scores, "creepScore"),
        vision,
        ally_kills,
        enemy_kills,
        items: live_items(me),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHAMPIONS: &str = include_str!("../../tests/fixtures/lol/champions.json");

    #[test]
    fn parse_phase_maps_client_phases() {
        assert_eq!(parse_phase(r#""None""#).unwrap(), Phase::Idle);
        assert_eq!(parse_phase(r#""Lobby""#).unwrap(), Phase::Idle);
        assert_eq!(parse_phase(r#""Matchmaking""#).unwrap(), Phase::Queue);
        assert_eq!(parse_phase(r#""ReadyCheck""#).unwrap(), Phase::Queue);
        assert_eq!(parse_phase(r#""ChampSelect""#).unwrap(), Phase::ChampSelect);
        assert_eq!(parse_phase(r#""GameStart""#).unwrap(), Phase::InGame);
        assert_eq!(parse_phase(r#""InProgress""#).unwrap(), Phase::InGame);
        assert_eq!(parse_phase(r#""Reconnect""#).unwrap(), Phase::InGame);
        assert_eq!(parse_phase(r#""WaitingForStats""#).unwrap(), Phase::Ended);
        assert_eq!(parse_phase(r#""PreEndOfGame""#).unwrap(), Phase::Ended);
        assert_eq!(parse_phase(r#""EndOfGame""#).unwrap(), Phase::Ended);
        assert_eq!(parse_phase(r#""SomethingNew""#).unwrap(), Phase::Idle);
        assert!(parse_phase("{}").is_err());
    }

    #[test]
    fn queue_parsers_combine_normal_and_ranked_info() {
        let session = r#"{"gameData":{"queue":{"id":400}}}"#;
        let search = r#"{"timeInQueue":43.7,"estimatedQueueTime":92.1,"queueId":400}"#;
        let lobby = r#"{"gameConfig":{"queueId":400},"localMember":{"firstPositionPreference":"MIDDLE","secondPositionPreference":"TOP"}}"#;
        let q = build_queue(
            false,
            parse_session_queue(session),
            parse_search(search),
            parse_lobby(lobby),
        );
        assert_eq!(q.queue_id, Some(400));
        assert!(!q.champ_select);
        assert_eq!(q.elapsed_s, Some(43));
        assert_eq!(q.estimated_s, Some(92));
        assert_eq!(q.roles, ["MIDDLE", "TOP"]);

        let cs = build_queue(
            true,
            parse_session_queue(session),
            parse_search(search),
            parse_lobby(lobby),
        );
        assert!(cs.champ_select);
        assert_eq!(cs.elapsed_s, None);
        assert_eq!(cs.estimated_s, None);
        assert_eq!(cs.roles, ["MIDDLE", "TOP"]);
    }

    #[test]
    fn parse_lobby_ignores_unselected_and_duplicates() {
        let lobby = r#"{"gameConfig":{"queueId":450},"localMember":{"firstPositionPreference":"UNSELECTED","secondPositionPreference":"FILL"}}"#;
        let info = parse_lobby(lobby).unwrap();
        assert_eq!(info.queue_id, Some(450));
        assert_eq!(info.roles, ["FILL"]);
    }

    #[test]
    fn parse_live_game_reads_active_player_teams_and_items() {
        let catalog = parse_champion_catalog(CHAMPIONS).unwrap();
        let body = r#"{
            "activePlayer":{"riotId":"Joueur1#TEST","level":11},
            "allPlayers":[
                {"championName":"Aurelion Sol","rawChampionName":"game_character_displayname_AurelionSol","team":"ORDER","riotId":"Joueur1#TEST","scores":{"kills":6,"deaths":2,"assists":8,"creepScore":148,"wardScore":19.6},"items":[{"itemID":3089,"slot":1},{"itemID":6655,"slot":0},{"itemID":3340,"slot":6}]},
                {"championName":"Janna","rawChampionName":"game_character_displayname_Janna","team":"ORDER","riotId":"Ally#EUW","scores":{"kills":2,"deaths":1,"assists":12,"creepScore":22,"wardScore":30.0},"items":[]},
                {"championName":"Akali","rawChampionName":"game_character_displayname_Akali","team":"CHAOS","riotId":"Foe#EUW","scores":{"kills":5,"deaths":4,"assists":3,"creepScore":130,"wardScore":10.0},"items":[]}
            ],
            "gameData":{"gameMode":"CLASSIC","gameTime":1245.9}
        }"#;
        let g = parse_live_game(body, Some(400), &catalog).unwrap().unwrap();
        assert_eq!(g.champion_id, Some(136));
        assert_eq!(g.champion, "Aurelion Sol");
        assert_eq!(g.queue_id, Some(400));
        assert_eq!(g.game_mode.as_deref(), Some("CLASSIC"));
        assert_eq!(g.game_time_s, 1245);
        assert_eq!(g.level, 11);
        assert_eq!((g.kills, g.deaths, g.assists), (6, 2, 8));
        assert_eq!((g.cs, g.vision), (148, 20));
        assert_eq!((g.ally_kills, g.enemy_kills), (8, 5));
        assert_eq!(g.items, [6655, 3089]);
    }

    #[test]
    fn spectator_or_replay_without_active_player_returns_none() {
        let catalog = parse_champion_catalog(CHAMPIONS).unwrap();
        let spectator = r#"{
            "activePlayer":{"error":"Spectator mode doesn't currently support this feature"},
            "allPlayers":[{"championName":"Akali","team":"ORDER","riotId":"A#1","scores":{"kills":1}}],
            "gameData":{"gameMode":"CLASSIC","gameTime":300.0}
        }"#;
        assert_eq!(
            parse_live_game(spectator, Some(420), &catalog).unwrap(),
            None
        );

        let empty_active = r#"{"activePlayer":{},"allPlayers":[],"gameData":{"gameTime":10.0}}"#;
        assert_eq!(parse_live_game(empty_active, None, &catalog).unwrap(), None);
    }
}
