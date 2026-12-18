//! Secrets in the Windows Credential Manager: one generic credential per target name,
//! kept for the current user on this machine only (`CRED_PERSIST_LOCAL_MACHINE`).
//!
//! The secret goes in and out as a UTF-8 blob and is never logged here.
//! Source: <https://learn.microsoft.com/windows/win32/api/wincred/nf-wincred-credwritew>

use std::io;

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};

/// Reads the secret stored under `target`; `None` when there is none.
///
/// # Errors
/// Fails when the Credential Manager refuses, or the stored blob is not UTF-8.
pub fn read(target: &str) -> io::Result<Option<String>> {
    let name = HSTRING::from(target);
    let mut found: *mut CREDENTIALW = std::ptr::null_mut();
    // SAFETY: `name` is a NUL-terminated UTF-16 string that outlives the call; `found` is a
    // valid out pointer for the credential the call allocates.
    let read = unsafe { CredReadW(&name, CRED_TYPE_GENERIC, None, &mut found) };
    if let Err(error) = read {
        return if error.code() == ERROR_NOT_FOUND.to_hresult() {
            Ok(None)
        } else {
            Err(error.into())
        };
    }
    // SAFETY: the call succeeded, so `found` points to a credential whose blob holds
    // `CredentialBlobSize` bytes; both are only read before `CredFree` below.
    let secret = unsafe {
        let credential = &*found;
        let blob = if credential.CredentialBlob.is_null() {
            &[][..]
        } else {
            std::slice::from_raw_parts(
                credential.CredentialBlob,
                credential.CredentialBlobSize as usize,
            )
        };
        String::from_utf8(blob.to_vec())
    };
    // SAFETY: `found` was allocated by `CredReadW` and is freed exactly once; the copy
    // above no longer borrows it.
    unsafe { CredFree(found.cast()) };
    secret
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.utf8_error()))
}

/// Stores `secret` under `target`, replacing any earlier one.
///
/// # Errors
/// Fails when the Credential Manager refuses (for example a secret over its size limit).
pub fn write(target: &str, secret: &str) -> io::Result<()> {
    let name = HSTRING::from(target);
    let blob = secret.as_bytes();
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(name.as_ptr().cast_mut()),
        CredentialBlobSize: u32::try_from(blob.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "secret too large"))?,
        CredentialBlob: blob.as_ptr().cast_mut(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // SAFETY: `credential` points to the NUL-terminated target name and a blob of the stated
    // size, both of which outlive the call; `CredWriteW` copies them and does not write to
    // them, so the `cast_mut` calls never lead to a mutation.
    unsafe { CredWriteW(&credential, 0) }.map_err(io::Error::from)
}

/// Deletes the secret stored under `target`; deleting a missing one succeeds.
///
/// # Errors
/// Fails when the Credential Manager refuses.
pub fn delete(target: &str) -> io::Result<()> {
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

    /// Deletes the credential when dropped, so a failed assertion leaves nothing behind.
    struct Cleanup(String);

    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = delete(&self.0);
        }
    }

    #[test]
    fn round_trip() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let target = format!("Berth/test-{}-{nanos}", std::process::id());
        let _cleanup = Cleanup(target.clone());

        assert_eq!(read(&target).unwrap(), None);
        write(&target, "s3cret").unwrap();
        assert_eq!(read(&target).unwrap().as_deref(), Some("s3cret"));
        write(&target, "other").unwrap();
        assert_eq!(read(&target).unwrap().as_deref(), Some("other"));
        delete(&target).unwrap();
        assert_eq!(read(&target).unwrap(), None);
        delete(&target).unwrap();
    }
}
