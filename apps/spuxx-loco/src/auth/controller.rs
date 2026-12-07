use axum::{
    debug_handler,
    extract::Query,
    response::{IntoResponse, Redirect},
};
use axum_extra::extract::cookie::Cookie;
use loco_rs::prelude::*;

use crate::auth::cookie::create_oidc_state_cookie;

use super::extension::{Auth, AuthJar};
use super::r#type::{CallbackQuery, OidcState};

#[debug_handler]
async fn login(Auth(auth): Auth, AuthJar(jar): AuthJar) -> Result<impl IntoResponse> {
    let (auth_url, oidc_state) = auth.login();
    let cookie = create_oidc_state_cookie(oidc_state);
    Ok((jar.add(cookie), Redirect::to(auth_url.as_str())))
}

#[debug_handler]
async fn callback(
    Auth(auth): Auth,
    AuthJar(jar): AuthJar,
    Query(params): Query<CallbackQuery>,
) -> Result<impl IntoResponse> {
    let state_cookie = jar
        .get("oidc_state")
        .ok_or_else(|| Error::Unauthorized("Unauthorized".to_string()))?;

    let oidc_state: OidcState = serde_json::from_str(state_cookie.value())
        .map_err(|_| Error::Unauthorized("Invalid OIDC state cookie".to_string()))?;

    if params.state != oidc_state.csrf_token {
        return Err(Error::Unauthorized("State parameter mismatch".to_string()));
    }

    let user_info = auth
        .callback(params.code, oidc_state.pkce_verifier, oidc_state.nonce)
        .await?;

    let jar = jar.remove(Cookie::build("oidc_state").path("/").build());

    Ok((jar, format::json(user_info)?))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("auth")
        .add("/login", get(login))
        .add("/callback", get(callback))
}
