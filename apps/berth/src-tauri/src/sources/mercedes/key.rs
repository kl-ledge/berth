//! Which login key Mercedes refused.

use std::io;

/// Whether the key `sent` to Mercedes, `None` when there was none, is still the one `kept`: a
/// sign-in or a sign-out may have replaced it before the refusal came.
pub fn is_still_kept(kept: io::Result<Option<String>>, sent: Option<&str>) -> bool {
    kept.is_ok_and(|kept| kept.as_deref() == sent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_counts_only_for_the_key_that_was_sent() {
        let kept = |key: &str| Ok(Some(key.to_owned()));
        assert!(is_still_kept(kept("a"), Some("a")));
        assert!(is_still_kept(Ok(None), None));
        assert!(!is_still_kept(kept("b"), Some("a")), "signed in since");
        assert!(!is_still_kept(kept("b"), None), "signed in since");
        assert!(!is_still_kept(Ok(None), Some("a")), "signed out since");
        assert!(!is_still_kept(Err(io::Error::other("busy")), Some("a")));
    }
}
