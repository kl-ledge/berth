//! How a marker's actions merge with those inherited from other runs: no duplicates, and
//! one [`RestoreAction::WindowArranging`] at most, the first recorded.

use super::RestoreAction;

/// Whether `action` is one a marker holds once, whatever its value.
fn kept_once(action: &RestoreAction) -> bool {
    matches!(action, RestoreAction::WindowArranging { .. })
}

/// Appends to `list` each action of `more` it does not hold yet, in order. An action kept
/// once is skipped when `list` already holds one of its kind: the one there was recorded
/// first.
pub(super) fn merge_into(
    list: &mut Vec<RestoreAction>,
    more: impl IntoIterator<Item = RestoreAction>,
) {
    for action in more {
        let held = if kept_once(&action) {
            list.iter().any(kept_once)
        } else {
            list.contains(&action)
        };
        if !held {
            list.push(action);
        }
    }
}

/// A run's own `actions`, then `inherited` ones it does not hold. An inherited action kept
/// once replaces the run's own of its kind: the other run recorded it before this one.
///
/// "First wins" relies on Ruling 13: a run records [`RestoreAction::WindowArranging`] only
/// while the setting is still on, before it turns it off, so the first one recorded holds
/// the user's value.
pub(super) fn own_then_inherited(
    actions: &[RestoreAction],
    inherited: &[RestoreAction],
) -> Vec<RestoreAction> {
    let inherits_one = inherited.iter().any(kept_once);
    let mut all: Vec<RestoreAction> = actions
        .iter()
        .filter(|action| !(inherits_one && kept_once(action)))
        .cloned()
        .collect();
    merge_into(&mut all, inherited.iter().cloned());
    all
}
