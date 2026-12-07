use super::service::AuthService;
use axum::{
    extract::{Extension, FromRequestParts},
    http::{request::Parts, StatusCode},
    response::{IntoResponseParts, ResponseParts},
};
use axum_extra::extract::cookie::{Key, PrivateCookieJar};
use std::{convert::Infallible, sync::Arc};

pub(super) struct AuthJar(pub(super) PrivateCookieJar);

impl<S: Send + Sync> FromRequestParts<S> for AuthJar {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Extension(key) = Extension::<Key>::from_request_parts(parts, state)
            .await
            .map_err(|_| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Session key not configured",
                )
            })?;
        Ok(AuthJar(PrivateCookieJar::from_headers(&parts.headers, key)))
    }
}

impl IntoResponseParts for AuthJar {
    type Error = Infallible;

    fn into_response_parts(self, res: ResponseParts) -> Result<ResponseParts, Self::Error> {
        self.0.into_response_parts(res)
    }
}

/// Extracts `Arc<Auth>` from `Extension<Arc<Auth>>`, providing a clean extractor
/// that parallels `OidcJar` and removes `Extension(auth): Extension<Arc<Auth>>` boilerplate
/// from every handler.
pub(super) struct Auth(pub(super) Arc<AuthService>);

impl<S: Send + Sync> FromRequestParts<S> for Auth {
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Extension(auth) = Extension::<Arc<AuthService>>::from_request_parts(parts, state)
            .await
            .map_err(|_| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Auth service not configured",
                )
            })?;
        Ok(Auth(auth))
    }
}
