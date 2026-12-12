//! The League client's local API: the paths to ask and the parsers of its answers.
//!
//! Every parser returns `Err` on a shape it does not know and never panics.

use std::collections::HashMap;

use serde_json::Value;

use super::{Game, Rank};

/// Current player.
pub const SUMMONER_PATH: &str = "/lol-summoner/v1/current-summoner";
/// Current player's ranked standings.
pub const RANKED_PATH: &str = "/lol-ranked/v1/current-ranked-stats";
/// Current player's newest games.
pub const MATCHES_PATH: &str =
    "/lol-match-history/v1/products/lol/current-summoner/matches?begIndex=0&endIndex=49";
/// Champion names by id.
pub const CHAMPIONS_PATH: &str = "/lol-game-data/assets/v1/champion-summary.json";

/// The signed-in player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    /// Display name (the game name, without the tag line).
    pub name: String,
    /// Unique id the match history identifies the player by.
    pub puuid: String,
}

/// The player's standings in the two ranked queues.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranks {
    /// Ranked solo/duo.
    pub solo: Option<Rank>,
    /// Ranked flex.
    pub flex: Option<Rank>,
}

fn json(body: &str) -> Result<Value, String> {
    serde_json::from_str(body).map_err(|e| format!("not JSON: {e}"))
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)?.as_str().filter(|s| !s.is_empty())
}

/// The longest name kept, in characters; a longer one is cut so the view stays
/// far below what the publisher accepts.
const MAX_NAME: usize = 64;

/// `s` cut to [`MAX_NAME`] characters, on a character boundary.
fn capped(s: &str) -> String {
    s.chars().take(MAX_NAME).collect()
}

fn num(v: &Value, key: &str) -> u32 {
    v.get(key)
        .and_then(Value::as_u64)
        .map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX))
}

/// Reads the current player: `gameName` (else `displayName`), cut to 64
/// characters, and `puuid`.
pub fn parse_summoner(body: &str) -> Result<Player, String> {
    let v = json(body)?;
    let puuid = text(&v, "puuid").ok_or("summoner without puuid")?;
    let name = text(&v, "gameName")
        .or_else(|| text(&v, "displayName"))
        .ok_or("summoner without name")?;
    Ok(Player {
        name: capped(name),
        puuid: puuid.to_string(),
    })
}

fn rank(entry: &Value) -> Option<Rank> {
    let tier = text(entry, "tier").unwrap_or("").to_uppercase();
    // The client gives never-played queues an empty tier with `isProvisional`
    // true: that is no rank yet, placements included.
    if tier.is_empty() || tier == "NONE" {
        return None;
    }
    let provisional = entry
        .get("isProvisional")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let division = text(entry, "division")
        .filter(|d| !d.eq_ignore_ascii_case("NA"))
        .map(str::to_uppercase);
    Some(Rank {
        tier,
        division,
        lp: num(entry, "leaguePoints"),
        provisional,
    })
}

/// Reads the ranked standings, finding each queue by its entries' `queueType`
/// and never by the key of `queueMap`.
pub fn parse_ranked(body: &str) -> Result<Ranks, String> {
    let v = json(body)?;
    let map = v
        .get("queueMap")
        .and_then(Value::as_object)
        .ok_or("ranked stats without queueMap")?;
    let by_type = |queue_type: &str| {
        map.values()
            .find(|e| text(e, "queueType") == Some(queue_type))
            .and_then(rank)
    };
    Ok(Ranks {
        solo: by_type("RANKED_SOLO_5x5"),
        flex: by_type("RANKED_FLEX_SR"),
    })
}

fn game(g: &Value, puuid: &str, champions: &HashMap<u32, String>) -> Option<Game> {
    let id = g
        .get("participantIdentities")?
        .as_array()?
        .iter()
        .find(|i| i.get("player").and_then(|p| text(p, "puuid")) == Some(puuid))?
        .get("participantId")?
        .as_u64()?;
    let p = g
        .get("participants")?
        .as_array()?
        .iter()
        .find(|p| p.get("participantId").and_then(Value::as_u64) == Some(id))?;
    let stats = p.get("stats")?;
    // A game whose result is unknown is skipped rather than counted as a loss.
    let win = stats.get("win")?.as_bool()?;
    let champion_id = num(p, "championId");
    let duration_s = num(g, "gameDuration");
    let cs =
        u64::from(num(stats, "totalMinionsKilled")) + u64::from(num(stats, "neutralMinionsKilled"));
    let cs_per_min = if duration_s == 0 {
        0.0
    } else {
        (cs as f64 * 60.0 / f64::from(duration_s)) as f32
    };
    Some(Game {
        champion_id,
        champion: champions
            .get(&champion_id)
            .map(|name| capped(name))
            .unwrap_or_else(|| champion_id.to_string()),
        queue_id: num(g, "queueId"),
        duration_s,
        kills: num(stats, "kills"),
        deaths: num(stats, "deaths"),
        assists: num(stats, "assists"),
        cs_per_min: if cs_per_min.is_finite() {
            cs_per_min
        } else {
            0.0
        },
        win,
    })
}

/// Reads the match history into the player's own lines, newest first; a game
/// where `puuid` is not found, or whose `stats.win` is not a boolean, is skipped.
pub fn parse_matches(
    body: &str,
    puuid: &str,
    champions: &HashMap<u32, String>,
) -> Result<Vec<Game>, String> {
    let v = json(body)?;
    let list = v
        .get("games")
        .and_then(|g| g.get("games"))
        .and_then(Value::as_array)
        .ok_or("match history without games.games")?;
    let mut found: Vec<(u64, Game)> = list
        .iter()
        .filter_map(|g| {
            let created = g.get("gameCreation").and_then(Value::as_u64).unwrap_or(0);
            game(g, puuid, champions).map(|game| (created, game))
        })
        .collect();
    found.sort_by_key(|a| std::cmp::Reverse(a.0));
    Ok(found.into_iter().map(|(_, g)| g).collect())
}

/// Reads the champion list into names by id, each cut to 64 characters;
/// non-positive ids are ignored.
pub fn parse_champions(body: &str) -> Result<HashMap<u32, String>, String> {
    let v = json(body)?;
    let list = v.as_array().ok_or("champion list is not an array")?;
    let names: HashMap<u32, String> = list
        .iter()
        .filter_map(|c| {
            let id = u32::try_from(c.get("id")?.as_i64()?)
                .ok()
                .filter(|&i| i > 0)?;
            Some((id, capped(text(c, "name")?)))
        })
        .collect();
    if names.is_empty() {
        return Err("no champion in the list".into());
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SUMMONER: &str = include_str!("../../tests/fixtures/lol/summoner.json");
    const RANKED: &str = include_str!("../../tests/fixtures/lol/ranked.json");
    const MASTER: &str = include_str!("../../tests/fixtures/lol/ranked-master.json");
    const UNRANKED: &str = include_str!("../../tests/fixtures/lol/ranked-unranked.json");
    const MATCHES: &str = include_str!("../../tests/fixtures/lol/matches.json");
    const CHAMPIONS: &str = include_str!("../../tests/fixtures/lol/champions.json");

    #[test]
    fn parse_summoner_reads_name_and_puuid() {
        let p = parse_summoner(SUMMONER).unwrap();
        assert_eq!(p.name, "Joueur1");
        assert_eq!(p.puuid, "puuid-1");
        let p = parse_summoner(r#"{"gameName":"","displayName":"Old","puuid":"x"}"#).unwrap();
        assert_eq!(p.name, "Old");
    }

    #[test]
    fn parse_ranked_finds_queues_by_queue_type() {
        let body = r#"{"queueMap":{
            "a":{"queueType":"RANKED_FLEX_SR","tier":"GOLD","division":"IV","leaguePoints":12},
            "b":{"queueType":"RANKED_SOLO_5x5","tier":"GOLD","division":"I","leaguePoints":3,"isProvisional":false}}}"#;
        let r = parse_ranked(body).unwrap();
        assert_eq!(r.solo.unwrap().division.as_deref(), Some("I"));
        assert_eq!(r.flex.unwrap().division.as_deref(), Some("IV"));
    }

    #[test]
    fn parse_ranked_reads_the_fixture_values() {
        let r = parse_ranked(RANKED).unwrap();
        let solo = r.solo.unwrap();
        assert_eq!(
            (solo.tier.as_str(), solo.division.as_deref(), solo.lp),
            ("PLATINUM", Some("II"), 64)
        );
        let flex = r.flex.unwrap();
        assert_eq!(
            (flex.tier.as_str(), flex.division.as_deref(), flex.lp),
            ("GOLD", Some("IV"), 12)
        );
    }

    #[test]
    fn parse_ranked_unranked_gives_none() {
        let r = parse_ranked(UNRANKED).unwrap();
        assert_eq!(r.solo, None);
        assert_eq!(r.flex, None);
    }

    #[test]
    fn apex_tiers_have_no_division() {
        let solo = parse_ranked(MASTER).unwrap().solo.unwrap();
        assert_eq!(solo.tier, "MASTER");
        assert_eq!(solo.division, None);
        assert_eq!(solo.lp, 210);
    }

    #[test]
    fn an_empty_or_none_tier_is_no_rank_even_in_placements() {
        for tier in ["", "NONE"] {
            let body = format!(
                r#"{{"queueMap":{{"a":{{"queueType":"RANKED_SOLO_5x5","tier":"{tier}","isProvisional":true}}}}}}"#
            );
            assert_eq!(parse_ranked(&body).unwrap().solo, None, "{tier:?}");
        }
    }

    #[test]
    fn a_game_without_a_boolean_win_is_skipped() {
        let champions = parse_champions(CHAMPIONS).unwrap();
        let line = |win: &str| {
            format!(
                r#"{{"gameCreation":1,"participantIdentities":[{{"participantId":1,"player":{{"puuid":"p"}}}}],
                "participants":[{{"participantId":1,"championId":40,"stats":{{"kills":1{win}}}}}]}}"#
            )
        };
        let body = format!(
            r#"{{"games":{{"games":[{},{},{}]}}}}"#,
            line(""),
            line(r#","win":"yes""#),
            line(r#","win":true"#)
        );
        let games = parse_matches(&body, "p", &champions).unwrap();
        assert_eq!(games.len(), 1);
        assert!(games[0].win);
    }

    #[test]
    fn long_names_are_cut_to_64_characters() {
        let long = "é".repeat(100);
        let body = format!(r#"{{"gameName":"{long}","puuid":"p"}}"#);
        let player = parse_summoner(&body).unwrap();
        assert_eq!(player.name.chars().count(), 64);
        assert!(long.starts_with(&player.name));
        let body = format!(r#"[{{"id":1,"name":"{long}"}}]"#);
        let names = parse_champions(&body).unwrap();
        assert_eq!(names[&1].chars().count(), 64);
        let short = parse_champions(r#"[{"id":1,"name":"Annie"}]"#).unwrap();
        assert_eq!(short[&1], "Annie");
    }

    #[test]
    fn parse_matches_keeps_the_players_line() {
        let champions = parse_champions(CHAMPIONS).unwrap();
        let games = parse_matches(MATCHES, "puuid-1", &champions).unwrap();
        assert_eq!(games.len(), 25);
        let g = &games[0];
        assert_eq!(g.champion_id, 893);
        assert_eq!(Some(&g.champion), champions.get(&893));
        assert_eq!((g.kills, g.deaths, g.assists), (3, 5, 9));
        assert_eq!(g.duration_s, 1763);
        assert_eq!(g.queue_id, 440);
        assert!(!g.win);
        assert!((g.cs_per_min - 170.0 * 60.0 / 1763.0).abs() < 1e-3);
    }

    #[test]
    fn a_game_without_the_player_is_skipped() {
        let champions = parse_champions(CHAMPIONS).unwrap();
        assert!(parse_matches(MATCHES, "someone-else", &champions)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn a_body_that_is_not_the_expected_json_is_an_error() {
        let champions = HashMap::new();
        for body in ["[]", "{}", "<html>"] {
            assert!(parse_summoner(body).is_err(), "{body}");
            assert!(parse_ranked(body).is_err(), "{body}");
            assert!(parse_matches(body, "p", &champions).is_err(), "{body}");
            assert!(parse_champions(body).is_err(), "{body}");
        }
    }

    #[test]
    fn parse_champions_ignores_non_positive_ids() {
        let names = parse_champions(CHAMPIONS).unwrap();
        assert_eq!(names.get(&40).map(String::as_str), Some("Janna"));
        assert!(names.keys().all(|&id| id > 0));
    }
}
