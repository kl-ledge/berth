//! Post-game parsing and summary helpers: `/lol-end-of-game/v1/eog-stats-block`,
//! ranked totals for LP delta detection, and match-history result fallback.
//!
//! Pure logic only; no HTTP or timers.

use serde_json::Value;

use super::live::ChampionCatalog;
use super::{Ended, InGame, Rank, FLEX_QUEUE_ID, SOLO_QUEUE_ID};

/// End-of-game stats block served by the local League client.
pub const EOG_PATH: &str = "/lol-end-of-game/v1/eog-stats-block";

const MAX_NAME: usize = 64;

/// Total ranked games played per queue, used to tell whether a post-game ranked
/// read has settled even when LP stayed at 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RankedTotals {
    /// Wins + losses in ranked solo/duo.
    pub solo_games: u32,
    /// Wins + losses in ranked flex.
    pub flex_games: u32,
}

/// The newest game in the match history, for detecting a newly recorded match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LatestMatch {
    /// Match id.
    pub game_id: u64,
    /// Champion id played.
    pub champion_id: u32,
    /// Queue id.
    pub queue_id: u32,
    /// Whether the player won.
    pub win: bool,
}

/// Fields extracted from `/lol-end-of-game/v1/eog-stats-block`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EogSummary {
    /// Victory or defeat, when reported.
    pub win: Option<bool>,
    /// Queue id when known.
    pub queue_id: Option<u32>,
    /// Champion id when known.
    pub champion_id: Option<u32>,
    /// Champion name, when known.
    pub champion: Option<String>,
    /// Duration in seconds.
    pub duration_s: Option<u32>,
    /// Kills.
    pub kills: u32,
    /// Deaths.
    pub deaths: u32,
    /// Assists.
    pub assists: u32,
    /// Creep score (lane + jungle).
    pub cs: u32,
    /// Vision score, when present.
    pub vision: Option<u32>,
    /// Non-zero item ids in slots 0..=5.
    pub items: Vec<u32>,
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)?.as_str().filter(|s| !s.is_empty())
}

fn num(v: &Value, key: &str) -> u32 {
    v.get(key)
        .and_then(Value::as_u64)
        .map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX))
}

fn pos_u32(v: &Value, key: &str) -> Option<u32> {
    let n = v.get(key)?.as_u64()?;
    u32::try_from(n).ok().filter(|&x| x > 0)
}

fn stat_flag(stats: &Value, key: &str) -> Option<bool> {
    let v = stats.get(key)?;
    if let Some(b) = v.as_bool() {
        return Some(b);
    }
    v.as_u64().map(|n| n > 0)
}

fn queue_id_from_type(queue_type: &str) -> Option<u32> {
    match queue_type {
        "RANKED_SOLO_5x5" => Some(SOLO_QUEUE_ID),
        "RANKED_FLEX_SR" => Some(FLEX_QUEUE_ID),
        "ARAM_UNRANKED_5x5" | "ARAM" => Some(450),
        "NORMAL" => Some(400),
        "CHERRY" => Some(1700),
        _ => None,
    }
}

/// Parses `/lol-end-of-game/v1/eog-stats-block` into an [`EogSummary`].
pub fn parse_eog(body: &str, catalog: &ChampionCatalog) -> Option<EogSummary> {
    let v: Value = serde_json::from_str(body).ok()?;
    let local = v.get("localPlayer")?;
    let stats = local.get("stats").unwrap_or(&Value::Null);
    let win = match (stat_flag(stats, "WIN"), stat_flag(stats, "LOSE")) {
        (Some(true), _) => Some(true),
        (_, Some(true)) => Some(false),
        (Some(false), _) => Some(false),
        _ => v
            .get("teams")
            .and_then(Value::as_array)
            .and_then(|teams| {
                teams.iter().find(|t| {
                    t.get("isPlayerTeam")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                })
            })
            .and_then(|t| {
                t.get("isWinningTeam")
                    .and_then(Value::as_bool)
                    .or_else(|| t.get("stats").and_then(|s| stat_flag(s, "WIN")))
            }),
    };
    let champion_id = pos_u32(local, "championId");
    let champion = champion_id
        .and_then(|id| catalog.name(id).map(str::to_string))
        .or_else(|| text(local, "championName").map(|s| s.chars().take(MAX_NAME).collect()));
    let queue_id =
        pos_u32(&v, "queueId").or_else(|| text(&v, "queueType").and_then(queue_id_from_type));
    let duration_s = pos_u32(&v, "gameLength");
    let cs = num(stats, "MINIONS_KILLED").saturating_add(num(stats, "NEUTRAL_MINIONS_KILLED"));
    let vision = stats
        .get("VISION_SCORE")
        .and_then(Value::as_u64)
        .map(|n| u32::try_from(n).unwrap_or(u32::MAX));
    let items: Vec<u32> = ["ITEM0", "ITEM1", "ITEM2", "ITEM3", "ITEM4", "ITEM5"]
        .into_iter()
        .filter_map(|k| pos_u32(stats, k))
        .collect();
    Some(EogSummary {
        win,
        queue_id,
        champion_id,
        champion,
        duration_s,
        kills: num(stats, "CHAMPIONS_KILLED"),
        deaths: num(stats, "NUM_DEATHS"),
        assists: num(stats, "ASSISTS"),
        cs,
        vision,
        items,
    })
}

/// Reads total played games (`wins + losses`) per ranked queue from `/lol-ranked/v1/current-ranked-stats`.
///
/// # Errors
///
/// When `body` is not JSON or lacks `queueMap`.
pub fn parse_ranked_totals(body: &str) -> Result<RankedTotals, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("not JSON: {e}"))?;
    let map = v
        .get("queueMap")
        .and_then(Value::as_object)
        .ok_or("ranked stats without queueMap")?;
    let games_of = |queue_type: &str| {
        map.values()
            .find(|e| text(e, "queueType") == Some(queue_type))
            .map_or(0, |e| num(e, "wins").saturating_add(num(e, "losses")))
    };
    Ok(RankedTotals {
        solo_games: games_of("RANKED_SOLO_5x5"),
        flex_games: games_of("RANKED_FLEX_SR"),
    })
}

/// Reads the newest game of `puuid` from `/lol-match-history/.../matches`.
pub fn parse_latest_match(body: &str, puuid: &str) -> Option<LatestMatch> {
    let v: Value = serde_json::from_str(body).ok()?;
    let list = v.get("games")?.get("games")?.as_array()?;
    let mut best: Option<(u64, LatestMatch)> = None;
    for g in list {
        let created = g.get("gameCreation").and_then(Value::as_u64).unwrap_or(0);
        let pid = g
            .get("participantIdentities")?
            .as_array()?
            .iter()
            .find(|i| i.get("player").and_then(|p| text(p, "puuid")) == Some(puuid))
            .and_then(|i| i.get("participantId"))
            .and_then(Value::as_u64);
        let Some(pid) = pid else { continue };
        let Some(p) = g
            .get("participants")
            .and_then(Value::as_array)
            .and_then(|arr| {
                arr.iter()
                    .find(|p| p.get("participantId").and_then(Value::as_u64) == Some(pid))
            })
        else {
            continue;
        };
        let Some(win) = p
            .get("stats")
            .and_then(|s| s.get("win"))
            .and_then(Value::as_bool)
        else {
            continue;
        };
        let game_id = g.get("gameId").and_then(Value::as_u64).unwrap_or(0);
        let entry = LatestMatch {
            game_id,
            champion_id: num(p, "championId"),
            queue_id: num(g, "queueId"),
            win,
        };
        if best.is_none_or(|(prev, _)| created > prev) {
            best = Some((created, entry));
        }
    }
    best.map(|(_, m)| m)
}

/// Builds an initial [`Ended`] view from the last live-game snapshot.
pub fn ended_from_live(live: &InGame) -> Ended {
    Ended {
        win: None,
        queue_id: live.queue_id,
        game_mode: live.game_mode.clone(),
        champion_id: live.champion_id,
        champion: live.champion.clone(),
        duration_s: live.game_time_s,
        kills: live.kills,
        deaths: live.deaths,
        assists: live.assists,
        cs: live.cs,
        vision: Some(live.vision),
        items: live.items.clone(),
        lp_delta: None,
        rank_after: None,
    }
}

/// Builds an [`Ended`] view directly from an [`EogSummary`] (when Berth started
/// while the client was already on the post-game screen).
pub fn ended_from_eog(eog: &EogSummary) -> Ended {
    let champion = eog
        .champion
        .clone()
        .or_else(|| eog.champion_id.map(|id| id.to_string()))
        .unwrap_or_default();
    Ended {
        win: eog.win,
        queue_id: eog.queue_id,
        game_mode: None,
        champion_id: eog.champion_id,
        champion,
        duration_s: eog.duration_s.unwrap_or(0),
        kills: eog.kills,
        deaths: eog.deaths,
        assists: eog.assists,
        cs: eog.cs,
        vision: eog.vision,
        items: eog.items.clone(),
        lp_delta: None,
        rank_after: None,
    }
}

/// Enriches an [`Ended`] view with authoritative end-of-game stats.
pub fn apply_eog(ended: &mut Ended, eog: &EogSummary) {
    if eog.win.is_some() {
        ended.win = eog.win;
    }
    if ended.queue_id.is_none() {
        ended.queue_id = eog.queue_id;
    }
    if ended.champion_id.is_none() {
        ended.champion_id = eog.champion_id;
    }
    if ended.champion.is_empty() {
        if let Some(name) = &eog.champion {
            ended.champion = name.clone();
        }
    }
    if let Some(d) = eog.duration_s {
        ended.duration_s = d;
    }
    if eog.kills > 0 || eog.deaths > 0 || eog.assists > 0 {
        ended.kills = eog.kills;
        ended.deaths = eog.deaths;
        ended.assists = eog.assists;
    }
    if eog.cs > 0 {
        ended.cs = eog.cs;
    }
    if eog.vision.is_some() {
        ended.vision = eog.vision;
    }
    if !eog.items.is_empty() {
        ended.items = eog.items.clone();
    }
}

/// Fills a missing `win` (and `queue_id` if absent) from a match that just
/// appeared in the player's history.
pub fn apply_latest_match(ended: &mut Ended, latest: LatestMatch) {
    if ended.win.is_none() {
        ended.win = Some(latest.win);
    }
    if ended.queue_id.is_none() && latest.queue_id > 0 {
        ended.queue_id = Some(latest.queue_id);
    }
}

/// Computes `(lp_delta, rank_after)` once a ranked standing has updated after
/// a ranked game (`420` solo or `440` flex).
///
/// Returns `None` for non-ranked games or while the post-game ranked stats have
/// not updated yet. When tier or division changed (promotion, demotion, or
/// placements finishing), `lp_delta` is `None` and `rank_after` carries the new
/// standing.
pub fn lp_change(
    queue_id: Option<u32>,
    before: Option<&Rank>,
    before_games: u32,
    after: Option<&Rank>,
    after_games: u32,
) -> Option<(Option<i32>, Option<Rank>)> {
    if !matches!(queue_id, Some(SOLO_QUEUE_ID | FLEX_QUEUE_ID)) {
        return None;
    }
    if before == after && after_games <= before_games {
        return None;
    }
    let delta = match (before, after) {
        (Some(b), Some(a)) if b.tier == a.tier && b.division == a.division => {
            Some(i32::try_from(a.lp).unwrap_or(i32::MAX) - i32::try_from(b.lp).unwrap_or(i32::MAX))
        }
        _ => None,
    };
    Some((delta, after.cloned()))
}

#[cfg(test)]
mod tests {
    use super::super::live::parse_champion_catalog;
    use super::*;

    const CHAMPIONS: &str = include_str!("../../tests/fixtures/lol/champions.json");
    const RANKED: &str = include_str!("../../tests/fixtures/lol/ranked.json");
    const MATCHES: &str = include_str!("../../tests/fixtures/lol/matches.json");

    fn rank(tier: &str, division: Option<&str>, lp: u32) -> Rank {
        Rank {
            tier: tier.into(),
            division: division.map(str::to_string),
            lp,
            provisional: false,
        }
    }

    #[test]
    fn parse_eog_reads_result_stats_and_items() {
        let catalog = parse_champion_catalog(CHAMPIONS).unwrap();
        let body = r#"{
            "gameLength":1860,
            "queueType":"RANKED_SOLO_5x5",
            "localPlayer":{
                "championId":136,
                "stats":{
                    "WIN":1,
                    "CHAMPIONS_KILLED":8,
                    "NUM_DEATHS":2,
                    "ASSISTS":11,
                    "MINIONS_KILLED":180,
                    "NEUTRAL_MINIONS_KILLED":12,
                    "VISION_SCORE":24,
                    "ITEM0":6655,
                    "ITEM1":3020,
                    "ITEM2":0
                }
            }
        }"#;
        let eog = parse_eog(body, &catalog).unwrap();
        assert_eq!(eog.win, Some(true));
        assert_eq!(eog.queue_id, Some(420));
        assert_eq!(eog.champion_id, Some(136));
        assert_eq!(eog.champion.as_deref(), Some("Aurelion Sol"));
        assert_eq!(eog.duration_s, Some(1860));
        assert_eq!((eog.kills, eog.deaths, eog.assists), (8, 2, 11));
        assert_eq!((eog.cs, eog.vision), (192, Some(24)));
        assert_eq!(eog.items, [6655, 3020]);
    }

    #[test]
    fn parse_ranked_totals_and_latest_match_read_fixtures() {
        let totals = parse_ranked_totals(RANKED).unwrap();
        assert_eq!(totals.solo_games, 52 + 47);
        assert_eq!(totals.flex_games, 31 + 29);

        let latest = parse_latest_match(MATCHES, "puuid-1").unwrap();
        assert_eq!(latest.game_id, 1_000_001);
        assert_eq!(latest.champion_id, 893);
        assert_eq!(latest.queue_id, 440);
        assert!(!latest.win);
    }

    #[test]
    fn lp_change_handles_same_division_promotion_normal_and_lag() {
        let before = rank("PLATINUM", Some("II"), 64);
        let after_win = rank("PLATINUM", Some("II"), 86);
        let after_promo = rank("PLATINUM", Some("I"), 12);

        // Normal game: never shows LP.
        assert_eq!(
            lp_change(Some(400), Some(&before), 10, Some(&after_win), 11),
            None
        );
        // Ranked stats not updated yet.
        assert_eq!(
            lp_change(Some(420), Some(&before), 10, Some(&before), 10),
            None
        );
        // Same tier & division: shows delta and new rank.
        assert_eq!(
            lp_change(Some(420), Some(&before), 10, Some(&after_win), 11),
            Some((Some(22), Some(after_win)))
        );
        // Loss at 0 LP where LP stayed 0 but games incremented: 0 delta.
        let zero = rank("GOLD", Some("IV"), 0);
        assert_eq!(
            lp_change(Some(440), Some(&zero), 5, Some(&zero), 6),
            Some((Some(0), Some(zero)))
        );
        // Promotion: no delta, new rank shown.
        assert_eq!(
            lp_change(Some(420), Some(&before), 10, Some(&after_promo), 11),
            Some((None, Some(after_promo)))
        );
    }
}
