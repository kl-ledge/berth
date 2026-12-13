//! The League of Legends widget's data and the pure half of its client: the
//! parsers for the local League client's answers, the live game API, the views
//! built from them, and the on-disk cache of the profile view.
//!
//! Nothing here touches the network or the file system beyond the cache module;
//! the app fetches the client and live paths exported here and hands the bodies
//! to the parsers.

mod cache;
mod client;
mod ended;
mod images;
mod live;
mod lockfile;
mod profile;
mod session;

use std::time::Duration;

use serde::{Deserialize, Serialize};

pub use cache::{load, save};
pub use client::{
    parse_champions, parse_matches, parse_ranked, parse_summoner, Player, Ranks, CHAMPIONS_PATH,
    MATCHES_PATH, RANKED_PATH, SUMMONER_PATH,
};
pub use ended::{
    apply_eog, apply_latest_match, ended_from_eog, ended_from_live, lp_change, parse_eog,
    parse_latest_match, parse_ranked_totals, EogSummary, LatestMatch, RankedTotals, EOG_PATH,
};
pub use images::{
    champion_detail_path, image_file, image_path, parse_items, parse_splash_path, ITEMS_PATH,
};
pub use live::{
    build_queue, parse_champion_catalog, parse_live_game, parse_lobby, parse_phase, parse_search,
    parse_session_queue, ChampionCatalog, LobbyInfo, Phase, SearchInfo, LIVE_DATA_PATH, LIVE_PORT,
    LOBBY_PATH, PHASE_PATH, SEARCH_PATH, SESSION_PATH,
};
pub use lockfile::{parse_lockfile, Lockfile};
pub use profile::build;
pub use session::{Fetch, Session, SessionTick};

/// How many of the newest games feed the averages and the results strip.
pub const RECENT: usize = 20;
/// How many of the newest games the tile lists.
pub const SHOWN: usize = 5;
/// Queue id of ranked solo/duo games.
pub const SOLO_QUEUE_ID: u32 = 420;
/// Queue id of ranked flex games.
pub const FLEX_QUEUE_ID: u32 = 440;
/// Pause between two looks for the League client process.
pub const PROCESS_STEP: Duration = Duration::from_secs(5);
/// Pause between two reads of the game phase while idle or at end of game.
pub const PHASE_STEP: Duration = Duration::from_secs(5);
/// Pause between two live readings while in queue, champion select, or in game.
pub const LIVE_STEP: Duration = Duration::from_secs(1);
/// Pause between two refreshes of the profile.
pub const PROFILE_STEP: Duration = Duration::from_secs(300);

/// The ranked queue the tile shows by default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Queue {
    /// Ranked flex.
    Flex,
    /// Ranked solo/duo; also what any other queue name in the settings file reads as
    /// (`serde(other)` must sit on the last variant).
    #[default]
    #[serde(other)]
    Solo,
}

/// The widget's settings.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LolSettings {
    /// Which queue the tile shows.
    pub queue: Queue,
}

/// A ranked standing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rank {
    /// Tier in capitals, as the client gives it (`PLATINUM`, `MASTER`).
    pub tier: String,
    /// Division (`I` to `IV`); `None` for the apex tiers and when unknown.
    pub division: Option<String>,
    /// League points.
    pub lp: u32,
    /// Still in placement games.
    pub provisional: bool,
}

/// One finished game of the player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    /// Champion id.
    pub champion_id: u32,
    /// Champion name, or its id when the name is unknown.
    pub champion: String,
    /// Queue id of the game.
    pub queue_id: u32,
    /// Duration in seconds.
    pub duration_s: u32,
    /// Kills.
    pub kills: u32,
    /// Deaths.
    pub deaths: u32,
    /// Assists.
    pub assists: u32,
    /// Minions killed per minute, lane and jungle together.
    pub cs_per_min: f32,
    /// Whether the player's team won.
    pub win: bool,
}

/// The averages over the newest games of a queue view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recent {
    /// Games won.
    pub wins: u32,
    /// Games lost.
    pub losses: u32,
    /// (kills + assists) / max(deaths, 1) over all those games; `None` without a game.
    pub kda: Option<f32>,
    /// Mean minions per minute; `None` without a game.
    pub cs_per_min: Option<f32>,
    /// One entry per game, true for a win, newest first, at most [`RECENT`].
    pub results: Vec<bool>,
}

/// What the tile shows for one queue (or for all of them).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueView {
    /// Ranked standing, when the player has one in this queue.
    pub rank: Option<Rank>,
    /// Averages over the newest games.
    pub recent: Recent,
    /// The newest games, at most [`SHOWN`].
    pub games: Vec<Game>,
}

/// What the tile shows while matchmaking or in champion select.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueState {
    /// Queue id when known (`420` solo, `440` flex, `400` normal draft, `450` ARAM…).
    pub queue_id: Option<u32>,
    /// True during champion select, false while searching or in ready check.
    pub champ_select: bool,
    /// Seconds spent in queue, when known.
    pub elapsed_s: Option<u32>,
    /// Estimated wait in seconds, when known.
    pub estimated_s: Option<u32>,
    /// Preferred positions (`TOP`, `JUNGLE`, `MIDDLE`, `BOTTOM`, `UTILITY`, `FILL`), at most 2.
    pub roles: Vec<String>,
}

/// What the tile shows while a game is in progress.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InGame {
    /// Champion id when resolved from the champion catalog.
    pub champion_id: Option<u32>,
    /// Champion display name.
    pub champion: String,
    /// Queue id from the gameflow session, when known.
    pub queue_id: Option<u32>,
    /// Game mode from the live API (`CLASSIC`, `ARAM`, `CHERRY`…), fallback when `queue_id` is absent.
    pub game_mode: Option<String>,
    /// Game clock in seconds, from `allgamedata`.
    pub game_time_s: u32,
    /// Champion level.
    pub level: u32,
    /// Kills.
    pub kills: u32,
    /// Deaths.
    pub deaths: u32,
    /// Assists.
    pub assists: u32,
    /// Creep score.
    pub cs: u32,
    /// Ward / vision score.
    pub vision: u32,
    /// Total kills of the player's team.
    pub ally_kills: u32,
    /// Total kills of the opposing team.
    pub enemy_kills: u32,
    /// Non-zero item ids in the six main inventory slots.
    pub items: Vec<u32>,
}

/// What the tile shows while the client is on the post-game screen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ended {
    /// Victory (`Some(true)`), defeat (`Some(false)`), or `None` while waiting for stats.
    pub win: Option<bool>,
    /// Queue id when known.
    pub queue_id: Option<u32>,
    /// Game mode fallback when `queue_id` is absent.
    pub game_mode: Option<String>,
    /// Champion id when known.
    pub champion_id: Option<u32>,
    /// Champion display name.
    pub champion: String,
    /// Game duration in seconds.
    pub duration_s: u32,
    /// Kills.
    pub kills: u32,
    /// Deaths.
    pub deaths: u32,
    /// Assists.
    pub assists: u32,
    /// Total creep score.
    pub cs: u32,
    /// Vision score, when known.
    pub vision: Option<u32>,
    /// Non-zero item ids in the six main inventory slots.
    pub items: Vec<u32>,
    /// LP delta for a ranked game when tier and division stayed the same.
    pub lp_delta: Option<i32>,
    /// Standing after the game (only for a ranked game once updated).
    pub rank_after: Option<Rank>,
}

/// Which view the League tile is currently displaying.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LolState {
    /// No profile has been read yet.
    Unset,
    /// The player's profile (rank and recent games).
    Profile,
    /// Searching for a match or in champion select.
    Queue,
    /// Live game score.
    InGame,
    /// Post-game summary.
    Ended,
}

/// What the League widget shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LolView {
    /// Which state the tile displays.
    pub state: LolState,
    /// The player's display name.
    pub player: Option<String>,
    /// When the profile was read, in ms since the epoch.
    pub seen_at: Option<u64>,
    /// The client is reachable; false when the profile comes from the cache.
    pub live: bool,
    /// Ranked solo/duo.
    pub solo: QueueView,
    /// Ranked flex.
    pub flex: QueueView,
    /// Every queue; no rank.
    pub all: QueueView,
    /// Present when `state` is [`LolState::Queue`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<QueueState>,
    /// Present when `state` is [`LolState::InGame`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_game: Option<InGame>,
    /// Present when `state` is [`LolState::Ended`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Ended>,
}
