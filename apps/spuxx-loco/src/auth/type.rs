use serde::{Deserialize, Serialize};

/// Short-lived cookie payload persisted across the IDP redirect boundary.
/// Encrypted with AES-256-GCM via `OidcJar` so its contents are opaque to the browser.
#[derive(Serialize, Deserialize)]
pub(super) struct OidcState {
    pub(super) pkce_verifier: String,
    pub(super) nonce: String,
    pub(super) csrf_token: String,
}

/// Query parameters sent by the IDP to `/auth/callback`.
#[derive(Deserialize)]
pub(super) struct CallbackQuery {
    pub(super) code: String,
    pub(super) state: String,
}

/// Basic user information extracted from the verified ID token.
#[derive(Serialize)]
pub struct Session {
    pub sub: String,
}
