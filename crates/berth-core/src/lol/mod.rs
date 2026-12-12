//! The League of Legends widget's data and the pure half of its client: the
//! parsers for the local League client's answers, the profile view built from
//! them, and the on-disk cache of that view.
//!
//! Nothing here touches the network or the file system beyond [`cache`]; the
//! app fetches the paths in [`client`] and hands the bodies to the parsers.

mod cache;
mod client;
mod images;
mod lockfile;
mod profile;

use std::time::Duration;

use serde::{Deserialize, Serialize};

pub use cache::{load, save};
pub use client::{
    parse_champions, parse_matches, parse_ranked, parse_summoner, Player, Ranks, CHAMPIONS_PATH,
    MATCHES_PATH, RANKED_PATH, SUMMONER_PATH,
};
pub use images::{image_file, image_path};
pub use lockfile::{parse_lockfile, Lockfile};
pub use profile::build;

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
/// Pause between two reads of the game phase.
pub const PHASE_STEP: Duration = Duration::from_secs(5);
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

/// Whether the view carries a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LolState {
    /// No profile has been read yet.
    Unset,
    /// A profile is present.
    Profile,
}

/// What the League widget shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LolView {
    /// Whether a profile is present.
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
}
