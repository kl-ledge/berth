//! Commands of the Mercedes settings section: signing in and out of Mercedes me
//! and choosing the car. Granted to the settings window only
//! (`capabilities/settings.json`).

use berth_core::core::Refusal;
use berth_core::mercedes::{mask_email, SignInError};
use berth_shell::credentials;
use tauri::{AppHandle, Manager};

use crate::app;
use crate::log;
use crate::mercedes_http::MercedesHttp;
use crate::sources::mercedes::{clear_cache, device_id, signed_in, wake};

/// Where the refresh token is kept; the source reads it from here.
const TARGET: &str = "Berth/mercedes";

/// What the log says of a failed sign-in: the kind, never a detail.
fn error_kind(error: SignInError) -> &'static str {
    match error {
        SignInError::Refused => "refused",
        SignInError::TwoFactor => "two-factor",
        SignInError::LegalTexts => "legal texts",
        SignInError::NoCar => "no car",
        SignInError::Unavailable => "unavailable",
    }
}

/// Signs in to Mercedes me and keeps the account: the refresh token in the
/// Credential Manager, the e-mail and the cars in the settings, the access
/// token handed to the source for its first readings. The device id is made
/// and kept at the first try. The error is the French text to show.
#[tauri::command]
pub async fn mercedes_sign_in(
    app: AppHandle,
    email: String,
    password: String,
) -> Result<(), String> {
    let masked = mask_email(&email);
    let device = device_id(&app);
    let signed = {
        let email = email.clone();
        let app = app.clone();
        // `sign_in` blocks (it enters the async runtime, and may wait minutes): the
        // password is moved in and dropped there.
        tauri::async_runtime::spawn_blocking(move || match app.try_state::<MercedesHttp>() {
            Some(http) => http.sign_in(&device, &email, &password),
            None => Err(SignInError::Unavailable),
        })
        .await
        .unwrap_or(Err(SignInError::Unavailable))
    };
    let (tokens, cars) = signed.map_err(|e| {
        log::line(&format!("mercedes: sign-in -> {}", error_kind(e)));
        e.message().to_owned()
    })?;
    // Without a refresh token the sign-in could not last.
    let Some(refresh) = tokens.refresh else {
        log::line("mercedes: sign-in -> no login key");
        return Err(SignInError::Unavailable.message().to_owned());
    };
    let written = credentials::write(TARGET, &refresh);
    if let Err(e) = &written {
        log::line(&format!("mercedes: sign-in -> login key not saved: {e}"));
        // Late, Windows took it all the same.
        if e.kind() != std::io::ErrorKind::TimedOut {
            return Err(SignInError::Unavailable.message().to_owned());
        }
    }
    app::intent(&app, |core| {
        core.set_mercedes_account(email, cars);
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    log::line(&format!("mercedes: sign-in -> ok ({masked})"));
    signed_in(tokens.access, tokens.expires_in_s);
    Ok(())
}

/// What the sign-out answers when the login key stayed in the Credential
/// Manager.
const KEY_NOT_DELETED: &str =
    "La clé de connexion n'a pas pu être effacée du Gestionnaire d'identifiants.";

/// Signs out: the login key, the account in the settings and the cached view go.
/// The account and the cache go even when the key cannot be deleted; the error
/// then says so, in French.
#[tauri::command]
pub async fn mercedes_sign_out(app: AppHandle) -> Result<(), String> {
    let deleted = credentials::delete(TARGET);
    if let Err(e) = &deleted {
        log::line(&format!("mercedes: login key not deleted -> {e}"));
    }
    let signed_out = app::intent(&app, |core| {
        core.sign_out_mercedes();
        Ok(())
    });
    clear_cache();
    wake();
    signed_out.map_err(|e| e.to_string())?;
    deleted.map_err(|_| KEY_NOT_DELETED.to_owned())
}

/// Chooses the car the widget follows.
#[tauri::command]
pub async fn set_mercedes_car(app: AppHandle, fin: String) -> Result<(), Refusal> {
    app::intent(&app, |core| {
        core.set_mercedes_car(fin);
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logged_kind_carries_no_detail() {
        for (error, kind) in [
            (SignInError::Refused, "refused"),
            (SignInError::TwoFactor, "two-factor"),
            (SignInError::LegalTexts, "legal texts"),
            (SignInError::NoCar, "no car"),
            (SignInError::Unavailable, "unavailable"),
        ] {
            assert_eq!(error_kind(error), kind);
        }
    }
}
