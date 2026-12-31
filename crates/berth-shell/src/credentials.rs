//! Secrets in the Windows Credential Manager: one generic credential per target name,
//! kept for the current user on this machine only (`CRED_PERSIST_LOCAL_MACHINE`).
//!
//! The secret goes in and out as a UTF-8 blob and is never logged here.
//!
//! Just after a write, Windows may still give the former credential, or none: measured on
//! 2026-12-31, once in 384 runs of `round_trip` with six processes at a time. Worse, a deleted
//! credential may come back after it was seen gone, when another process changes others at that
//! moment: with two at a time, 30 runs of these tests, all green, left 5 credentials; with six,
//! 24 runs left 10. With one, 25 runs left none, but a run of the whole suite, one test program
//! after the other, left 2: it can happen without a second Berth. The cause is not known; a
//! write may be lost the same way, which was not measured. No wait here covers that: whoever
//! needs it looks again later, as the widgets' vault of the app does.
//!
//! [`write`] and [`delete`] return only once the change is read back, a second later at most:
//! never on the main thread. [`write_as`] and [`delete_now`] do not wait: their caller sees to
//! it.
//!
//! Source: <https://learn.microsoft.com/windows/win32/api/wincred/nf-wincred-credwritew>

use std::io;
use std::thread::sleep;

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::{ERROR_NOT_ENOUGH_MEMORY, ERROR_NOT_FOUND};
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredEnumerateW, CredFree, CredReadW, CredWriteW, CREDENTIALW,
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
};

mod settled;

use settled::settled;

/// Reads the secret stored under `target`; `None` when there is none.
///
/// # Errors
/// Fails when the Credential Manager refuses, or the stored blob is not UTF-8.
pub fn read(target: &str) -> io::Result<Option<String>> {
    let Some(blob) = with(target, |credential| blob(credential).to_vec())? else {
        return Ok(None);
    };
    String::from_utf8(blob)
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.utf8_error()))
}

/// Reads the user name of the credential stored under `target`, empty when it has none;
/// `None` when there is no credential.
///
/// # Errors
/// Fails when the Credential Manager refuses.
pub fn read_user(target: &str) -> io::Result<Option<String>> {
    with(target, |credential| text(credential.UserName))
}

/// The secret of a credential that Windows gave and that was not freed yet.
fn blob(credential: &CREDENTIALW) -> &[u8] {
    if credential.CredentialBlob.is_null() {
        return &[];
    }
    // SAFETY: Windows gave this credential, whose blob holds `CredentialBlobSize` bytes and is
    // freed with it, after this borrow.
    unsafe {
        std::slice::from_raw_parts(
            credential.CredentialBlob,
            credential.CredentialBlobSize as usize,
        )
    }
}

/// What `take` copies out of the credential stored under `target`; `None` when there is none.
fn with<T>(target: &str, take: impl FnOnce(&CREDENTIALW) -> T) -> io::Result<Option<T>> {
    let name = HSTRING::from(target);
    let mut found: *mut CREDENTIALW = std::ptr::null_mut();
    // SAFETY: `name` is a NUL-terminated UTF-16 string that outlives the call; `found` is a
    // valid out pointer for the credential the call allocates.
    if let Err(error) = unsafe { CredReadW(&name, CRED_TYPE_GENERIC, None, &mut found) } {
        return none_when_not_found(error);
    }
    // SAFETY: the call succeeded, so `found` points to a credential, only read before
    // `CredFree` below.
    let taken = take(unsafe { &*found });
    // SAFETY: `found` was allocated by `CredReadW` and is freed exactly once; what was taken
    // is a copy.
    unsafe { CredFree(found.cast()) };
    Ok(Some(taken))
}

fn none_when_not_found<T>(error: windows::core::Error) -> io::Result<Option<T>> {
    if error.code() == ERROR_NOT_FOUND.to_hresult() {
        Ok(None)
    } else {
        Err(error.into())
    }
}

/// A text of a credential that Windows gave and that was not freed yet.
fn text(text: PWSTR) -> String {
    if text.is_null() {
        return String::new();
    }
    // SAFETY: not null, so a NUL-terminated string within the credential's allocation.
    String::from_utf16_lossy(unsafe { text.as_wide() })
}

/// The targets of the generic credentials whose name starts with `prefix`, without case, as
/// Windows compares them. `prefix` has no `*`.
///
/// # Errors
/// Fails when the Credential Manager refuses.
pub fn targets(prefix: &str) -> io::Result<Vec<String>> {
    let filter = HSTRING::from(format!("{prefix}*"));
    let (mut count, mut found) = (0, std::ptr::null_mut());
    // SAFETY: `filter` is a NUL-terminated UTF-16 string that outlives the call; `count` and
    // `found` are valid out pointers.
    if let Err(error) = unsafe { CredEnumerateW(&filter, None, &mut count, &mut found) } {
        return none_when_not_found(error).map(Option::unwrap_or_default);
    }
    // SAFETY: the call succeeded, so `found` points to `count` pointers to credentials, only
    // read before `CredFree` below.
    let all = unsafe { std::slice::from_raw_parts(found, count as usize) };
    let generic = all.iter().filter_map(|&one| {
        // SAFETY: as above, each of them points to a credential.
        let one = unsafe { &*one };
        (one.Type == CRED_TYPE_GENERIC).then(|| text(one.TargetName))
    });
    let targets = generic.collect();
    // SAFETY: `found` was allocated by `CredEnumerateW` as one block and is freed exactly once;
    // the names are copies.
    unsafe { CredFree(found.cast()) };
    Ok(targets)
}

/// Stores `secret` under `target`, replacing any earlier one. May wait, see the module.
///
/// # Errors
/// Fails when the Credential Manager refuses (for example a secret over its size limit). With
/// [`io::ErrorKind::TimedOut`], it took the secret, but did not give it back within a second.
pub fn write(target: &str, secret: &str) -> io::Result<()> {
    store(target, PWSTR::null(), secret)?;
    settled(|| Ok(read(target)?.as_deref() == Some(secret)), sleep)
}

/// Stores `secret` under `target` with the user name that [`read_user`] gives back, replacing
/// any earlier one. Does not wait: see the module.
///
/// # Errors
/// Fails when the Credential Manager refuses, with [`io::ErrorKind::StorageFull`] when it is
/// full.
pub fn write_as(target: &str, user: &str, secret: &str) -> io::Result<()> {
    let name = HSTRING::from(user);
    store(target, PWSTR(name.as_ptr().cast_mut()), secret)
}

/// `user` is null, or a NUL-terminated string that outlives the call.
fn store(target: &str, user: PWSTR, secret: &str) -> io::Result<()> {
    let name = HSTRING::from(target);
    let bytes = secret.as_bytes();
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(name.as_ptr().cast_mut()),
        UserName: user,
        CredentialBlobSize: u32::try_from(bytes.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "secret too large"))?,
        CredentialBlob: bytes.as_ptr().cast_mut(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // SAFETY: `credential` points to NUL-terminated names and a blob of the stated size, all of
    // which outlive the call; `CredWriteW` copies them and does not write to them, so the
    // `cast_mut` calls never lead to a mutation.
    unsafe { CredWriteW(&credential, 0) }.map_err(|error| {
        // What a full Credential Manager answers: seen on 2026-12-31, with 427 credentials more.
        if error.code() == ERROR_NOT_ENOUGH_MEMORY.to_hresult() {
            io::Error::new(io::ErrorKind::StorageFull, error)
        } else {
            error.into()
        }
    })
}

/// Deletes the secret stored under `target`; deleting a missing one succeeds. May wait, see the
/// module.
///
/// # Errors
/// Fails when the Credential Manager refuses. With [`io::ErrorKind::TimedOut`], it took the
/// change, but still gave the secret after a second.
pub fn delete(target: &str) -> io::Result<()> {
    delete_now(target)?;
    settled(|| Ok(with(target, |_| ())?.is_none()), sleep)
}

/// As [`delete`], without the wait: see the module.
///
/// # Errors
/// Fails when the Credential Manager refuses.
pub fn delete_now(target: &str) -> io::Result<()> {
    let name = HSTRING::from(target);
    // SAFETY: `name` is a NUL-terminated UTF-16 string that outlives the call.
    match unsafe { CredDeleteW(&name, CRED_TYPE_GENERIC, None) } {
        Err(error) if error.code() != ERROR_NOT_FOUND.to_hresult() => Err(error.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deletes the credentials when dropped, so a failed assertion leaves nothing behind; then
    /// once more, since one may come back (see the module).
    struct Cleanup(Vec<String>);

    impl Drop for Cleanup {
        fn drop(&mut self) {
            for wait in [0, 500] {
                sleep(std::time::Duration::from_millis(wait));
                for target in &self.0 {
                    let _ = delete_now(target);
                }
            }
        }
    }

    #[test]
    fn round_trip() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let target = format!("Berth/test-{}-{nanos}", std::process::id());
        let _cleanup = Cleanup(vec![target.clone()]);

        assert_eq!(read(&target).unwrap(), None);
        write(&target, "s3cret").unwrap();
        assert_eq!(read(&target).unwrap().as_deref(), Some("s3cret"));
        write(&target, "other").unwrap();
        assert_eq!(read(&target).unwrap().as_deref(), Some("other"));
        delete(&target).unwrap();
        assert_eq!(read(&target).unwrap(), None);
        delete(&target).unwrap();
    }

    #[test]
    fn a_user_name_comes_back_and_targets_are_found_by_their_start() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = format!("Berth/test-{}-{nanos}", std::process::id());
        let names = [
            format!("{root}/jeu/cle"),
            format!("{root}/jeu/compte"),
            format!("{root}/jeu-2/cle"),
        ];
        let _cleanup = Cleanup(names.to_vec());
        let jeu = format!("{root}/jeu/");
        assert_eq!(targets(&jeu).unwrap(), Vec::<String>::new());
        assert_eq!(read_user(&names[0]).unwrap(), None);

        write(&names[0], "s3cret").unwrap();
        write_as(&names[1], "prénom@exemple.be", &"x".repeat(2_560)).unwrap();
        write(&names[2], "s3cret").unwrap();
        // `write_as` does not wait.
        settled(|| Ok(read_user(&names[1])?.is_some()), sleep).unwrap();
        assert_eq!(read_user(&names[0]).unwrap().as_deref(), Some(""));
        let user = read_user(&names[1]).unwrap();
        assert_eq!(user.as_deref(), Some("prénom@exemple.be"));
        assert_eq!(read(&names[1]).unwrap().unwrap().len(), 2_560);

        let mut found = targets(&jeu).unwrap();
        found.sort();
        assert_eq!(found, names[..2]);
    }
}
