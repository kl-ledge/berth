//! How a marker's actions merge with those inherited from other runs: no duplicates, and
//! one [`RestoreAction::EdgeSnapping`] and one [`RestoreAction::WindowArranging`] at most,
//! the first recorded.

use std::mem::discriminant;

use super::RestoreAction;

/// Whether `list` holds an action of `action`'s kind, a kind a marker keeps once whatever
/// its value; `false` for an action of any other kind.
fn holds_its_kind(list: &[RestoreAction], action: &RestoreAction) -> bool {
    let kept_once = matches!(
        action,
        RestoreAction::EdgeSnapping(_) | RestoreAction::WindowArranging { .. }
    );
    kept_once
        && list
            .iter()
            .any(|other| discriminant(other) == discriminant(action))
}

/// Appends to `list` each action of `more` it does not hold yet, in order. An action kept
/// once is skipped when `list` already holds one of its kind: the one there was recorded
/// first.
pub(super) fn merge_into(
    list: &mut Vec<RestoreAction>,
    more: impl IntoIterator<Item = RestoreAction>,
) {
    for action in more {
        if !holds_its_kind(list, &action) && !list.contains(&action) {
            list.push(action);
        }
    }
}

/// A run's own `actions`, then `inherited` ones it does not hold. An inherited action kept
/// once replaces the run's own of its kind: the other run recorded it before this one.
///
/// "First wins" relies on Ruling 13: a run records [`RestoreAction::EdgeSnapping`] before it
/// turns snapping off, so the first one recorded holds the user's values.
pub(super) fn own_then_inherited(
    actions: &[RestoreAction],
    inherited: &[RestoreAction],
) -> Vec<RestoreAction> {
    let mut all: Vec<RestoreAction> = actions
        .iter()
        .filter(|action| !holds_its_kind(inherited, action))
        .cloned()
        .collect();
    merge_into(&mut all, inherited.iter().cloned());
    all
}
