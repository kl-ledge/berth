//! The profile view, built from what the client answered.

use super::client::{Player, Ranks};
use super::{
    Game, LolState, LolView, QueueView, Recent, FLEX_QUEUE_ID, RECENT, SHOWN, SOLO_QUEUE_ID,
};

fn recent(games: &[Game]) -> Recent {
    let games = &games[..games.len().min(RECENT)];
    let wins = games.iter().filter(|g| g.win).count() as u32;
    let kda = (!games.is_empty()).then(|| {
        // In u64: a count the parser clamped to u32::MAX must not overflow the sum.
        let ka: u64 = games
            .iter()
            .map(|g| u64::from(g.kills) + u64::from(g.assists))
            .sum();
        let deaths: u64 = games.iter().map(|g| u64::from(g.deaths)).sum();
        (ka as f64 / deaths.max(1) as f64) as f32
    });
    let cs_per_min = (!games.is_empty())
        .then(|| games.iter().map(|g| g.cs_per_min).sum::<f32>() / games.len() as f32);
    Recent {
        wins,
        losses: games.len() as u32 - wins,
        kda: kda.filter(|v| v.is_finite()),
        cs_per_min: cs_per_min.filter(|v| v.is_finite()),
        results: games.iter().map(|g| g.win).collect(),
    }
}

fn view(rank: Option<super::Rank>, games: Vec<&Game>) -> QueueView {
    let games: Vec<Game> = games.into_iter().cloned().collect();
    QueueView {
        rank,
        recent: recent(&games),
        games: games.into_iter().take(SHOWN).collect(),
    }
}

/// Builds the live profile; `games` come newest first, `seen_at` in ms since the epoch.
pub fn build(player: &Player, ranks: Ranks, games: &[Game], seen_at: u64) -> LolView {
    let of = |id: u32| games.iter().filter(|g| g.queue_id == id).collect();
    LolView {
        state: LolState::Profile,
        player: Some(player.name.clone()),
        seen_at: Some(seen_at),
        live: true,
        solo: view(ranks.solo, of(SOLO_QUEUE_ID)),
        flex: view(ranks.flex, of(FLEX_QUEUE_ID)),
        all: view(None, games.iter().collect()),
    }
}

impl LolView {
    /// The view before any profile was read.
    pub fn unset() -> LolView {
        let empty = || view(None, Vec::new());
        LolView {
            state: LolState::Unset,
            player: None,
            seen_at: None,
            live: false,
            solo: empty(),
            flex: empty(),
            all: empty(),
        }
    }

    /// The same profile, marked as no longer read from the live client.
    pub fn stale(mut self) -> LolView {
        self.live = false;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::client::{parse_champions, parse_matches};
    use super::*;

    fn game(queue_id: u32, deaths: u32, duration_s: u32, win: bool) -> Game {
        Game {
            champion_id: 1,
            champion: "A".into(),
            queue_id,
            duration_s,
            kills: 4,
            deaths,
            assists: 2,
            cs_per_min: if duration_s == 0 { 0.0 } else { 6.0 },
            win,
        }
    }

    fn player() -> Player {
        Player {
            name: "Joueur1".into(),
            puuid: "puuid-1".into(),
        }
    }

    fn fixture_games() -> Vec<Game> {
        let champions =
            parse_champions(include_str!("../../tests/fixtures/lol/champions.json")).unwrap();
        parse_matches(
            include_str!("../../tests/fixtures/lol/matches.json"),
            "puuid-1",
            &champions,
        )
        .unwrap()
    }

    #[test]
    fn build_splits_games_by_queue() {
        let games = fixture_games();
        let v = build(
            &player(),
            Ranks {
                solo: None,
                flex: None,
            },
            &games,
            7,
        );
        assert_eq!(v.state, LolState::Profile);
        assert!(v.live);
        assert_eq!(v.seen_at, Some(7));
        assert!(!v.solo.games.is_empty() && v.solo.games.iter().all(|g| g.queue_id == 420));
        assert!(!v.flex.games.is_empty() && v.flex.games.iter().all(|g| g.queue_id == 440));
        assert_eq!(v.all.games.len(), SHOWN);
        assert!(v.all.recent.results.len() <= RECENT);
        assert_eq!(v.all.recent.results.len(), RECENT);
        assert_eq!(v.solo.recent.results.len(), 11);
        assert_eq!(v.all.games[0], games[0]);
    }

    #[test]
    fn build_on_no_games_has_no_averages() {
        let v = build(
            &player(),
            Ranks {
                solo: None,
                flex: None,
            },
            &[],
            1,
        );
        assert_eq!(v.all.recent.kda, None);
        assert_eq!(v.all.recent.cs_per_min, None);
        assert_eq!(v.all.recent.wins + v.all.recent.losses, 0);
    }

    #[test]
    fn zero_deaths_and_zero_duration_stay_finite() {
        let games = [game(420, 0, 0, true), game(420, 0, 0, false)];
        let v = build(
            &player(),
            Ranks {
                solo: None,
                flex: None,
            },
            &games,
            1,
        );
        assert_eq!(v.solo.recent.kda, Some(12.0));
        assert_eq!(v.solo.recent.cs_per_min, Some(0.0));
        assert_eq!((v.solo.recent.wins, v.solo.recent.losses), (1, 1));
    }

    #[test]
    fn clamped_counts_do_not_overflow() {
        let mut huge = game(420, u32::MAX, 60, true);
        huge.kills = u32::MAX;
        huge.assists = u32::MAX;
        let games = [huge.clone(), huge];
        let v = build(
            &player(),
            Ranks {
                solo: None,
                flex: None,
            },
            &games,
            1,
        );
        let kda = v.solo.recent.kda.unwrap();
        assert!(kda.is_finite());
        assert!((kda - 2.0).abs() < 1e-3, "{kda}");
    }

    #[test]
    fn unset_and_stale() {
        assert_eq!(LolView::unset().state, LolState::Unset);
        let v = build(
            &player(),
            Ranks {
                solo: None,
                flex: None,
            },
            &[],
            1,
        );
        assert!(!v.stale().live);
    }
}
