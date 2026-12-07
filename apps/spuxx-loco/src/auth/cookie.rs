use crate::{
    auth::{
        extension::AuthJar,
        r#type::{OidcState, Session},
    },
    config::env::ENV,
};
use axum_extra::extract::PrivateCookieJar;
use loco_rs::prelude::cookie::{Cookie, SameSite};
use loco_rs::prelude::Error;
use std::sync::LazyLock;

static OIDC_STATE_COOKIE_NAME: LazyLock<String> =
    LazyLock::new(|| format!("{}oidc_state", ENV.auth_cookie_prefix));
static SESSION_COOKIE_NAME: LazyLock<String> =
    LazyLock::new(|| format!("{}session", ENV.auth_cookie_prefix));

pub fn create_oidc_state_cookie(oidc_state: OidcState) -> Cookie<'static> {
    let cookie = Cookie::build((
        OIDC_STATE_COOKIE_NAME.to_string(),
        serde_json::to_string(&oidc_state).expect("OidcState should always serialize"),
    ))
    .http_only(true)
    .same_site(SameSite::Lax)
    .path("/")
    .build();
    cookie
}

pub fn read_oidc_state_cookie(jar: PrivateCookieJar) -> Result<OidcState, Error> {
    let unauthorized = || Error::Unauthorized("Unauthorized".to_string());
    let cookie = jar.get(&OIDC_STATE_COOKIE_NAME).ok_or_else(unauthorized)?;
    serde_json::from_str(cookie.value()).map_err(|_| unauthorized())
}

pub fn create_session_cookie(session: Session) -> Cookie<'static> {
    let cookie = Cookie::build((
        SESSION_COOKIE_NAME.to_string(),
        serde_json::to_string(&session).expect("Session should always serialize"),
    ))
    .http_only(true)
    .same_site(SameSite::Lax)
    .path("/")
    .build();
    cookie
}

#[cfg(test)]
mod tests {
    use crate::auth::{
        cookie::{create_oidc_state_cookie, create_session_cookie},
        r#type::{OidcState, Session},
    };

    #[test]
    fn creates_oidc_state_cookie() {
        let oidc_state = OidcState {
            nonce: "foo".to_string(),
            csrf_token: "bar".to_string(),
            pkce_verifier: "baz".to_string(),
        };
        let cookie = create_oidc_state_cookie(oidc_state);
        assert_eq!(cookie.encoded().to_string(), "spuxx_loco_oidc_state=%7B%22pkce_verifier%22%3A%22baz%22%2C%22nonce%22%3A%22foo%22%2C%22csrf_token%22%3A%22bar%22%7D; HttpOnly; SameSite=Lax; Path=/")
    }

    #[test]
    fn creates_session_cookie() {
        let session = Session {
            sub: "foo".to_string(),
        };
        let cookie = create_session_cookie(session);
        assert_eq!(
            cookie.encoded().to_string(),
            "spuxx_loco_session=%7B%22sub%22%3A%22foo%22%7D; HttpOnly; SameSite=Lax; Path=/"
        )
    }
}
