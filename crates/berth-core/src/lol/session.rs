//! Pure gameflow state machine for the League of Legends widget: follows
//! `/lol-gameflow/v1/gameflow-phase`, builds the `queue`, `inGame`, and `ended`
//! views, and tells the source when to poll again and when to refresh the
//! profile.
//!
//! Takes the HTTP fetchers as closures so the entire flow (including normal
//! games, ranked LP deltas, spectator mode, and "Close Client During Game") is
//! unit-tested without Windows or a network.

use std::time::Duration;

use super::ended::{
    apply_eog, apply_latest_match, ended_from_eog, ended_from_live, lp_change, parse_eog,
    LatestMatch, RankedTotals, EOG_PATH,
};
use super::live::{
    build_queue, parse_live_game, parse_lobby, parse_phase, parse_search, parse_session_queue,
    ChampionCatalog, Phase, LIVE_DATA_PATH, LOBBY_PATH, PHASE_PATH, SEARCH_PATH, SESSION_PATH,
};
use super::{
    Ended, InGame, LolView, QueueState, Rank, FLEX_QUEUE_ID, LIVE_STEP, PHASE_STEP, SOLO_QUEUE_ID,
};

/// Fetch closure returning raw response bytes or an error message.
pub type Fetch<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

/// Maximum post-game profile refresh attempts while staying on the end-of-game screen.
const MAX_ENDED_REFRESHES: u8 = 6;

/// Standing snapshot captured right before a game starts, for post-game LP diff.
#[derive(Debug, Clone)]
struct PreGame {
    solo: Option<Rank>,
    flex: Option<Rank>,
    totals: RankedTotals,
    latest_match_id: Option<u64>,
}

/// Result of one [`Session::step`] tick.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionTick {
    /// Transient view (`Queue`, `InGame`, `Ended`) to publish, or `None` to show the profile.
    pub view: Option<LolView>,
    /// True when the source should refresh the profile (`ranked` + `matches`) now.
    pub refresh_profile: bool,
    /// Suggested pause before the next tick.
    pub delay: Duration,
    /// True when the live game API on port 2999 answered actively (even if the
    /// client itself closed during the game).
    pub live_active: bool,
}

/// Tracks the client's gameflow phase and carries live game context into the
/// post-game summary.
#[derive(Debug, Default)]
pub struct Session {
    phase: Phase,
    active_queue_id: Option<u32>,
    pre_game: Option<PreGame>,
    last_live: Option<InGame>,
    ended: Option<Ended>,
    saw_live: bool,
    spectator: bool,
    post_game_refreshed: bool,
    ended_refreshes: u8,
}

fn fetch_text(fetch: Fetch, path: &str) -> Option<String> {
    let bytes = fetch(path).ok()?;
    String::from_utf8(bytes).ok()
}

fn is_ranked_queue(queue_id: Option<u32>) -> bool {
    matches!(queue_id, Some(SOLO_QUEUE_ID | FLEX_QUEUE_ID))
}

impl Session {
    /// Creates an idle session.
    pub fn new() -> Session {
        Session::default()
    }

    /// Resets transient session state (e.g. when the last `lol` tile is removed).
    pub fn reset(&mut self) {
        *self = Session::default();
    }

    /// Advances the session by one look at the client (if running) and the live
    /// game API on port 2999.
    pub fn step(
        &mut self,
        client: Option<Fetch>,
        live: Fetch,
        profile: &LolView,
        totals: RankedTotals,
        latest_match: Option<LatestMatch>,
        catalog: &ChampionCatalog,
    ) -> SessionTick {
        let Some(client) = client else {
            return self.step_without_client(live, profile, catalog);
        };

        let Some(phase_body) = fetch_text(client, PHASE_PATH) else {
            return self.step_phase_unavailable(live, profile, catalog);
        };
        let Ok(next_phase) = parse_phase(&phase_body) else {
            return self.step_phase_unavailable(live, profile, catalog);
        };

        let prev = self.phase;
        self.phase = next_phase;
        match next_phase {
            Phase::Idle => self.on_idle(prev),
            Phase::Queue | Phase::ChampSelect => {
                self.on_queue(client, profile, prev, next_phase == Phase::ChampSelect)
            }
            Phase::InGame => {
                self.on_in_game(client, live, profile, totals, latest_match, catalog, prev)
            }
            Phase::Ended => self.on_ended(client, profile, catalog),
        }
    }

    /// Incorporates a freshly read profile (after `refresh_profile` was honored)
    /// into an active `Ended` view, returning the updated view when still on the
    /// end-of-game screen.
    pub fn on_profile_updated(
        &mut self,
        profile: &LolView,
        totals: RankedTotals,
        latest_match: Option<LatestMatch>,
    ) -> Option<LolView> {
        let ended = self.ended.as_mut()?;
        let pre = self.pre_game.as_ref();
        if let Some(m) = latest_match {
            let is_new = pre.is_none_or(|p| p.latest_match_id != Some(m.game_id));
            if is_new {
                apply_latest_match(ended, m);
                if !is_ranked_queue(ended.queue_id) {
                    self.post_game_refreshed = true;
                }
            }
        }
        if ended.rank_after.is_none() {
            if let Some(pre) = pre {
                let change = match ended.queue_id {
                    Some(SOLO_QUEUE_ID) => lp_change(
                        ended.queue_id,
                        pre.solo.as_ref(),
                        pre.totals.solo_games,
                        profile.solo.rank.as_ref(),
                        totals.solo_games,
                    ),
                    Some(FLEX_QUEUE_ID) => lp_change(
                        ended.queue_id,
                        pre.flex.as_ref(),
                        pre.totals.flex_games,
                        profile.flex.rank.as_ref(),
                        totals.flex_games,
                    ),
                    _ => None,
                };
                if let Some((delta, rank_after)) = change {
                    ended.lp_delta = delta;
                    ended.rank_after = rank_after;
                    self.post_game_refreshed = true;
                }
            }
        }
        if self.phase == Phase::Ended {
            Some(profile.with_ended(ended.clone()))
        } else {
            None
        }
    }

    fn step_without_client(
        &mut self,
        live: Fetch,
        profile: &LolView,
        catalog: &ChampionCatalog,
    ) -> SessionTick {
        // Supports League's "Close Client During Game" setting: keep reading port 2999
        // while a game is in progress, and keep pre-game context until the client returns.
        if matches!(self.phase, Phase::ChampSelect | Phase::InGame) {
            if let Some(body) = fetch_text(live, LIVE_DATA_PATH) {
                if let Ok(Some(in_game)) = parse_live_game(&body, self.active_queue_id, catalog) {
                    self.phase = Phase::InGame;
                    self.saw_live = true;
                    self.spectator = false;
                    self.last_live = Some(in_game.clone());
                    return SessionTick {
                        view: Some(profile.with_in_game(in_game)),
                        refresh_profile: false,
                        delay: LIVE_STEP,
                        live_active: true,
                    };
                }
            }
        }
        self.phase = Phase::Idle;
        SessionTick {
            view: None,
            refresh_profile: false,
            delay: PHASE_STEP,
            live_active: false,
        }
    }

    fn step_phase_unavailable(
        &mut self,
        live: Fetch,
        profile: &LolView,
        catalog: &ChampionCatalog,
    ) -> SessionTick {
        if self.phase == Phase::InGame {
            if let Some(body) = fetch_text(live, LIVE_DATA_PATH) {
                if let Ok(Some(in_game)) = parse_live_game(&body, self.active_queue_id, catalog) {
                    self.saw_live = true;
                    self.last_live = Some(in_game.clone());
                    return SessionTick {
                        view: Some(profile.with_in_game(in_game)),
                        refresh_profile: false,
                        delay: LIVE_STEP,
                        live_active: true,
                    };
                }
            }
        }
        SessionTick {
            view: None,
            refresh_profile: false,
            delay: PHASE_STEP,
            live_active: false,
        }
    }

    fn clear_game_context(&mut self) {
        self.active_queue_id = None;
        self.pre_game = None;
        self.last_live = None;
        self.ended = None;
        self.saw_live = false;
        self.spectator = false;
        self.post_game_refreshed = false;
        self.ended_refreshes = 0;
    }

    fn on_idle(&mut self, prev: Phase) -> SessionTick {
        let leaving_game = matches!(prev, Phase::InGame | Phase::Ended) || self.saw_live;
        let refresh_profile = leaving_game && !self.post_game_refreshed && !self.spectator;
        if leaving_game {
            self.clear_game_context();
        } else {
            self.active_queue_id = None;
        }
        SessionTick {
            view: None,
            refresh_profile,
            delay: PHASE_STEP,
            live_active: false,
        }
    }

    fn on_queue(
        &mut self,
        client: Fetch,
        profile: &LolView,
        prev: Phase,
        champ_select: bool,
    ) -> SessionTick {
        let leaving_game = matches!(prev, Phase::InGame | Phase::Ended) || self.saw_live;
        let refresh_profile = leaving_game && !self.post_game_refreshed && !self.spectator;
        if leaving_game {
            self.clear_game_context();
        }
        let session_queue = fetch_text(client, SESSION_PATH).and_then(|b| parse_session_queue(&b));
        let lobby = fetch_text(client, LOBBY_PATH).and_then(|b| parse_lobby(&b));
        let search = if champ_select {
            None
        } else {
            fetch_text(client, SEARCH_PATH).and_then(|b| parse_search(&b))
        };
        let queue = build_queue(
            champ_select,
            session_queue.or(self.active_queue_id),
            search,
            lobby,
        );
        self.active_queue_id = queue.queue_id.or(self.active_queue_id);
        SessionTick {
            view: Some(profile.with_queue(queue)),
            refresh_profile,
            delay: LIVE_STEP,
            live_active: false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn on_in_game(
        &mut self,
        client: Fetch,
        live: Fetch,
        profile: &LolView,
        totals: RankedTotals,
        latest_match: Option<LatestMatch>,
        catalog: &ChampionCatalog,
        prev: Phase,
    ) -> SessionTick {
        if prev != Phase::InGame {
            self.pre_game = Some(PreGame {
                solo: profile.solo.rank.clone(),
                flex: profile.flex.rank.clone(),
                totals,
                latest_match_id: latest_match.map(|m| m.game_id),
            });
            self.ended = None;
            self.post_game_refreshed = false;
            self.ended_refreshes = 0;
            self.spectator = false;
            if let Some(q) = fetch_text(client, SESSION_PATH).and_then(|b| parse_session_queue(&b))
            {
                self.active_queue_id = Some(q);
            }
        } else if self.active_queue_id.is_none() {
            self.active_queue_id =
                fetch_text(client, SESSION_PATH).and_then(|b| parse_session_queue(&b));
        }

        if let Some(body) = fetch_text(live, LIVE_DATA_PATH) {
            match parse_live_game(&body, self.active_queue_id, catalog) {
                Ok(Some(in_game)) => {
                    self.saw_live = true;
                    self.spectator = false;
                    self.last_live = Some(in_game.clone());
                    return SessionTick {
                        view: Some(profile.with_in_game(in_game)),
                        refresh_profile: false,
                        delay: LIVE_STEP,
                        live_active: true,
                    };
                }
                Ok(None) => {
                    // Spectator or replay: keep the tile on the profile.
                    self.spectator = true;
                    return SessionTick {
                        view: None,
                        refresh_profile: false,
                        delay: PHASE_STEP,
                        live_active: false,
                    };
                }
                Err(_) => {}
            }
        }

        // Loading screen before port 2999 answers, or one transient error: keep the
        // previous live reading or champion select instead of flashing back to profile.
        let view = if let Some(last) = &self.last_live {
            Some(profile.with_in_game(last.clone()))
        } else if prev == Phase::ChampSelect || self.active_queue_id.is_some() {
            Some(profile.with_queue(QueueState {
                queue_id: self.active_queue_id,
                champ_select: true,
                elapsed_s: None,
                estimated_s: None,
                roles: Vec::new(),
            }))
        } else {
            None
        };
        SessionTick {
            view,
            refresh_profile: false,
            delay: LIVE_STEP,
            live_active: false,
        }
    }

    fn on_ended(
        &mut self,
        client: Fetch,
        profile: &LolView,
        catalog: &ChampionCatalog,
    ) -> SessionTick {
        if self.spectator {
            return SessionTick {
                view: None,
                refresh_profile: false,
                delay: PHASE_STEP,
                live_active: false,
            };
        }
        if self.ended.is_none() {
            if let Some(live) = &self.last_live {
                self.ended = Some(ended_from_live(live));
            }
        }
        if self.ended.as_ref().is_none_or(|e| e.win.is_none()) {
            if let Some(eog) = fetch_text(client, EOG_PATH).and_then(|b| parse_eog(&b, catalog)) {
                match &mut self.ended {
                    Some(ended) => apply_eog(ended, &eog),
                    None => self.ended = Some(ended_from_eog(&eog)),
                }
            }
        }
        let want_refresh = !self.post_game_refreshed && self.ended_refreshes < MAX_ENDED_REFRESHES;
        if want_refresh {
            self.ended_refreshes = self.ended_refreshes.saturating_add(1);
        }
        let view = self.ended.clone().map(|e| profile.with_ended(e));
        SessionTick {
            view,
            refresh_profile: want_refresh,
            delay: PHASE_STEP,
            live_active: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::client::{parse_ranked, parse_summoner};
    use super::super::live::parse_champion_catalog;
    use super::super::profile::build;
    use super::super::LolState;
    use super::*;

    const CHAMPIONS: &str = include_str!("../../tests/fixtures/lol/champions.json");
    const SUMMONER: &str = include_str!("../../tests/fixtures/lol/summoner.json");
    const RANKED: &str = include_str!("../../tests/fixtures/lol/ranked.json");

    fn catalog() -> ChampionCatalog {
        parse_champion_catalog(CHAMPIONS).unwrap()
    }

    fn base_profile() -> LolView {
        let player = parse_summoner(SUMMONER).unwrap();
        let ranks = parse_ranked(RANKED).unwrap();
        build(&player, ranks, &[], 1_000)
    }

    const LIVE_OK: &str = r#"{
        "activePlayer":{"riotId":"Joueur1#TEST","level":9},
        "allPlayers":[
            {"championName":"Aurelion Sol","rawChampionName":"game_character_displayname_AurelionSol","team":"ORDER","riotId":"Joueur1#TEST","scores":{"kills":5,"deaths":1,"assists":4,"creepScore":120,"wardScore":12.0},"items":[{"itemID":6655,"slot":0}]},
            {"championName":"Akali","rawChampionName":"game_character_displayname_Akali","team":"CHAOS","riotId":"Foe#EUW","scores":{"kills":3,"deaths":5,"assists":1,"creepScore":95,"wardScore":8.0},"items":[]}
        ],
        "gameData":{"gameMode":"CLASSIC","gameTime":900.0}
    }"#;

    #[test]
    fn normal_game_transitions_through_queue_champ_select_in_game_ended_and_profile() {
        let cat = catalog();
        let profile = base_profile();
        let totals = RankedTotals {
            solo_games: 99,
            flex_games: 60,
        };
        let prev_match = Some(LatestMatch {
            game_id: 10,
            champion_id: 40,
            queue_id: 420,
            win: true,
        });
        let mut session = Session::new();
        let no_live = |_: &str| Err("connection refused".to_string());

        // 1. Normal queue (queueId 400).
        let q_client = |path: &str| {
            match path {
            PHASE_PATH => Ok(br#""Matchmaking""#.to_vec()),
            SESSION_PATH => Ok(br#"{"gameData":{"queue":{"id":400}}}"#.to_vec()),
            SEARCH_PATH => Ok(br#"{"timeInQueue":18.4,"estimatedQueueTime":60.0,"queueId":400}"#.to_vec()),
            LOBBY_PATH => Ok(br#"{"gameConfig":{"queueId":400},"localMember":{"firstPositionPreference":"MIDDLE","secondPositionPreference":"TOP"}}"#.to_vec()),
            _ => Err("HTTP 404".to_string()),
        }
        };
        let tick = session.step(
            Some(&q_client),
            &no_live,
            &profile,
            totals,
            prev_match,
            &cat,
        );
        let view = tick.view.unwrap();
        assert_eq!(view.state, LolState::Queue);
        let q = view.queue.unwrap();
        assert_eq!(q.queue_id, Some(400));
        assert!(!q.champ_select);
        assert_eq!(q.elapsed_s, Some(18));
        assert_eq!(q.roles, ["MIDDLE", "TOP"]);
        assert_eq!(tick.delay, LIVE_STEP);

        // 2. Champion select.
        let cs_client = |path: &str| {
            match path {
            PHASE_PATH => Ok(br#""ChampSelect""#.to_vec()),
            SESSION_PATH => Ok(br#"{"gameData":{"queue":{"id":400}}}"#.to_vec()),
            LOBBY_PATH => Ok(br#"{"gameConfig":{"queueId":400},"localMember":{"firstPositionPreference":"MIDDLE"}}"#.to_vec()),
            _ => Err("HTTP 404".to_string()),
        }
        };
        let tick = session.step(
            Some(&cs_client),
            &no_live,
            &profile,
            totals,
            prev_match,
            &cat,
        );
        let q = tick.view.unwrap().queue.unwrap();
        assert!(q.champ_select);
        assert_eq!(q.elapsed_s, None);

        // 3. InGame: live data answers on port 2999.
        let game_client = |path: &str| match path {
            PHASE_PATH => Ok(br#""InProgress""#.to_vec()),
            SESSION_PATH => Ok(br#"{"gameData":{"queue":{"id":400}}}"#.to_vec()),
            _ => Err("HTTP 404".to_string()),
        };
        let live_ok = |_: &str| Ok(LIVE_OK.as_bytes().to_vec());
        let tick = session.step(
            Some(&game_client),
            &live_ok,
            &profile,
            totals,
            prev_match,
            &cat,
        );
        let view = tick.view.unwrap();
        assert_eq!(view.state, LolState::InGame);
        let g = view.in_game.unwrap();
        assert_eq!(g.queue_id, Some(400));
        assert_eq!(g.champion_id, Some(136));
        assert_eq!((g.ally_kills, g.enemy_kills), (5, 3));
        assert!(tick.live_active);

        // 4. End of game: EOG gives victory, no LP delta for normal queue.
        let eog_client = |path: &str| {
            match path {
            PHASE_PATH => Ok(br#""EndOfGame""#.to_vec()),
            EOG_PATH => Ok(br#"{"gameLength":1500,"queueType":"NORMAL","localPlayer":{"championId":136,"stats":{"WIN":1,"CHAMPIONS_KILLED":7,"NUM_DEATHS":2,"ASSISTS":8,"MINIONS_KILLED":160,"NEUTRAL_MINIONS_KILLED":10,"VISION_SCORE":21,"ITEM0":6655}}}"#.to_vec()),
            _ => Err("HTTP 404".to_string()),
        }
        };
        let tick = session.step(
            Some(&eog_client),
            &no_live,
            &profile,
            totals,
            prev_match,
            &cat,
        );
        assert!(tick.refresh_profile);
        let ended = tick.view.unwrap().ended.unwrap();
        assert_eq!(ended.win, Some(true));
        assert_eq!(ended.queue_id, Some(400));
        assert_eq!(ended.lp_delta, None);
        assert_eq!(ended.rank_after, None);

        // 5. Return to Lobby: back to profile.
        let idle_client = |path: &str| match path {
            PHASE_PATH => Ok(br#""Lobby""#.to_vec()),
            _ => Err("HTTP 404".to_string()),
        };
        let tick = session.step(
            Some(&idle_client),
            &no_live,
            &profile,
            totals,
            prev_match,
            &cat,
        );
        assert_eq!(tick.view, None);
        assert!(tick.refresh_profile);
        assert_eq!(tick.delay, PHASE_STEP);
    }

    #[test]
    fn ranked_game_computes_lp_delta_when_profile_updates() {
        let cat = catalog();
        let before = base_profile();
        let totals_before = RankedTotals {
            solo_games: 99,
            flex_games: 60,
        };
        let mut session = Session::new();
        let game_client = |path: &str| match path {
            PHASE_PATH => Ok(br#""InProgress""#.to_vec()),
            SESSION_PATH => Ok(br#"{"gameData":{"queue":{"id":420}}}"#.to_vec()),
            _ => Err("HTTP 404".to_string()),
        };
        let live_ok = |_: &str| Ok(LIVE_OK.as_bytes().to_vec());
        session.step(
            Some(&game_client),
            &live_ok,
            &before,
            totals_before,
            None,
            &cat,
        );

        let eog_client = |path: &str| match path {
            PHASE_PATH => Ok(br#""WaitingForStats""#.to_vec()),
            _ => Err("HTTP 404".to_string()),
        };
        let no_live = |_: &str| Err("connection refused".to_string());
        let tick = session.step(
            Some(&eog_client),
            &no_live,
            &before,
            totals_before,
            None,
            &cat,
        );
        assert!(tick.refresh_profile);
        assert_eq!(tick.view.unwrap().ended.unwrap().lp_delta, None);

        let mut after = before.clone();
        after.solo.rank.as_mut().unwrap().lp = 86;
        let totals_after = RankedTotals {
            solo_games: 100,
            flex_games: 60,
        };
        let updated = session
            .on_profile_updated(
                &after,
                totals_after,
                Some(LatestMatch {
                    game_id: 99,
                    champion_id: 136,
                    queue_id: 420,
                    win: true,
                }),
            )
            .unwrap();
        let ended = updated.ended.unwrap();
        assert_eq!(ended.win, Some(true));
        assert_eq!(ended.lp_delta, Some(22));
        assert_eq!(ended.rank_after.unwrap().lp, 86);
    }

    #[test]
    fn spectator_mode_stays_on_profile() {
        let cat = catalog();
        let profile = base_profile();
        let mut session = Session::new();
        let game_client = |path: &str| match path {
            PHASE_PATH => Ok(br#""InProgress""#.to_vec()),
            _ => Err("HTTP 404".to_string()),
        };
        let spectator = |_: &str| {
            Ok(br#"{"activePlayer":{"error":"Spectator"},"allPlayers":[],"gameData":{"gameTime":120}}"#.to_vec())
        };
        let tick = session.step(
            Some(&game_client),
            &spectator,
            &profile,
            RankedTotals::default(),
            None,
            &cat,
        );
        assert_eq!(tick.view, None);
        assert!(!tick.live_active);
    }

    #[test]
    fn close_client_during_game_keeps_reading_live_api() {
        let cat = catalog();
        let profile = base_profile();
        let mut session = Session::new();
        let cs_client = |path: &str| match path {
            PHASE_PATH => Ok(br#""ChampSelect""#.to_vec()),
            SESSION_PATH => Ok(br#"{"gameData":{"queue":{"id":400}}}"#.to_vec()),
            _ => Err("HTTP 404".to_string()),
        };
        let no_live = |_: &str| Err("connection refused".to_string());
        session.step(
            Some(&cs_client),
            &no_live,
            &profile,
            RankedTotals::default(),
            None,
            &cat,
        );

        let live_ok = |_: &str| Ok(LIVE_OK.as_bytes().to_vec());
        let tick = session.step(
            None,
            &live_ok,
            &profile,
            RankedTotals::default(),
            None,
            &cat,
        );
        assert!(tick.live_active);
        assert_eq!(tick.view.unwrap().state, LolState::InGame);
    }
}
