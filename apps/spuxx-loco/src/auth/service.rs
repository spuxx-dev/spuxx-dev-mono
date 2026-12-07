use loco_rs::prelude::{
    cookie::{Cookie, SameSite},
    *,
};
use openidconnect::{
    core::{CoreAuthenticationFlow, CoreClient, CoreProviderMetadata},
    reqwest,
    url::Url,
    AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointMaybeSet, EndpointNotSet,
    EndpointSet, IssuerUrl, Nonce, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope,
    TokenResponse,
};
use std::borrow::Cow;
use tracing::info;

use super::r#type::Session;
use crate::{auth::r#type::OidcState, config::env::ENV};

pub struct AuthService {
    client: CoreClient<
        EndpointSet,
        EndpointNotSet,
        EndpointNotSet,
        EndpointNotSet,
        EndpointMaybeSet,
        EndpointMaybeSet,
    >,
    http_client: reqwest::Client,
}

impl AuthService {
    pub async fn new() -> Result<Self> {
        let http_client = reqwest::ClientBuilder::new()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("Client should build");

        let issuer_url = Url::parse(&ENV.auth_issuer_url).expect("Url should parse");
        info!("Looking up IDP at '{}'", ENV.auth_issuer_url);
        let metadata =
            CoreProviderMetadata::discover_async(IssuerUrl::from_url(issuer_url), &http_client)
                .await
                .expect("Should discover IDP");

        info!(
            "Setting up OIDC client with client ID '{}'",
            ENV.auth_client_id
        );
        let client = CoreClient::from_provider_metadata(
            metadata,
            ClientId::new(ENV.auth_client_id.to_string()),
            Some(ClientSecret::new(ENV.auth_client_secret.to_string())),
        );

        info!("OIDC client set up successfully");
        Ok(Self {
            client,
            http_client,
        })
    }

    pub fn login(&self) -> (Url, OidcState) {
        let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();
        let (auth_url, csrf_token, nonce) = self
            .client
            .authorize_url(
                CoreAuthenticationFlow::AuthorizationCode,
                CsrfToken::new_random,
                Nonce::new_random,
            )
            .set_redirect_uri(Cow::Owned(Self::get_default_redirect_uri()))
            .add_scope(Scope::new("read".to_string()))
            .add_scope(Scope::new("write".to_string()))
            .set_pkce_challenge(pkce_challenge)
            .url();
        let oidc_state = OidcState {
            pkce_verifier: pkce_verifier.secret().to_owned(),
            nonce: nonce.secret().to_owned(),
            csrf_token: csrf_token.secret().to_owned(),
        };
        (auth_url, oidc_state)
    }

    pub async fn callback(
        &self,
        code: String,
        pkce_verifier_secret: String,
        nonce_secret: String,
    ) -> Result<Session> {
        let pkce_verifier = PkceCodeVerifier::new(pkce_verifier_secret);
        let nonce = Nonce::new(nonce_secret);

        let token_response = self
            .client
            .exchange_code(AuthorizationCode::new(code))
            .map_err(|e| Error::Message(e.to_string()))?
            .set_pkce_verifier(pkce_verifier)
            .request_async(&self.http_client)
            .await
            .map_err(|e| Error::Message(e.to_string()))?;

        let id_token = token_response
            .id_token()
            .ok_or_else(|| Error::Unauthorized("Server did not return an ID token".to_string()))?;

        let id_token_verifier = self.client.id_token_verifier();
        let claims = id_token
            .claims(&id_token_verifier, &nonce)
            .map_err(|e| Error::Unauthorized(e.to_string()))?;

        Ok(Session {
            sub: claims.subject().to_string(),
        })
    }

    fn get_default_redirect_uri() -> RedirectUrl {
        let uri: String = if ENV.auth_default_redirect_uri.starts_with("/") {
            format!("{}{}", { ENV.app_base_url.to_string() }, {
                ENV.auth_default_redirect_uri.to_string()
            })
        } else {
            ENV.auth_default_redirect_uri.to_string()
        };
        RedirectUrl::new(uri).expect("Should parse default redirect URI")
    }
}
