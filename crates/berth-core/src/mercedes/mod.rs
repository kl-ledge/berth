//! The unofficial Mercedes me app protocol, as far as Berth speaks it.
//!
//! These modules are pure: they decode the protobuf frames the Mercedes me
//! websocket pushes and encode the replies the app sends, with no I/O. The
//! field numbers come from the message definitions of ReneNulschDE/mbapi2020
//! (MIT licence), checked against the fixtures in `fixtures/`, which Google's
//! protobuf runtime serialized from the same definitions.
//!
//! The vehicle position fields (164, 165, 166) are never decoded: they are
//! skipped as unknown fields.

pub mod account;
pub mod client;
pub mod login;
pub mod proxy;
pub mod push;
pub mod schedule;
pub mod settings;
pub mod view;
pub mod wire;

pub use account::{cars, mask_email, mask_id, preheat_available, MercedesCar};
pub use client::{
    ack_assigned_vehicles, ack_capabilities, ack_command, ack_data_change, ack_status,
    pending_response, start_preheat, stop_preheat,
};
pub use login::{
    authorize_query, code_from_location, pass_step, resume_from_url, tokens, PassStep, Pkce,
    SignInError, Tokens,
};
pub use proxy::{connect_request, connect_status, https_proxy, Proxy};
pub use push::{
    decode_push, CarUpdate, CommandStatus, Measured, Push, COMMAND_FAILED, COMMAND_FINISHED,
};
pub use schedule::{hold, next_delay, night_left, Outcome, MAX_BACKOFF, QUIET, READ_EVERY};
pub use settings::{CarChoice, MercedesSettings, MercedesSettingsView, Session};
pub use view::{
    reauth, short_name, unset_view, view, waiting_view, CarState, Charge, MercedesView, Preheat,
    Program, ViewContext, ViewState,
};
pub use wire::WireError;
