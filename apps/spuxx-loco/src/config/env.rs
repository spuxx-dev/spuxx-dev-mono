use dotenvy::dotenv;
use spuxx_utils::env::config::EnvConfig;
use spuxx_utils::env::loader::{optional, required};
use std::sync::LazyLock;

pub struct Env {
    pub app_base_url: String,
    pub auth_issuer_url: String,
    pub auth_client_id: String,
    pub auth_client_secret: String,
    pub auth_default_redirect_uri: String,
    pub auth_cookie_secret: String,
    pub auth_cookie_prefix: String,
}

impl EnvConfig for Env {
    fn load() -> Self {
        #[allow(unused_must_use)]
        dotenv();
        Self {
            app_base_url: required::<String>("APP_BASE_URL"),
            auth_issuer_url: optional::<String>(
                "AUTH_ISSUER_URL",
                "https://keycloak.kalimdor.spuxx.dev/realms/main".to_string(),
            ),
            auth_client_id: optional::<String>("AUTH_CLIENT_ID", "spuxx-dev".to_string()),
            auth_client_secret: required::<String>("AUTH_CLIENT_SECRET"),
            auth_default_redirect_uri: optional::<String>(
                "AUTH_DEFAULT_REDIRECT_UI",
                "/auth/session".to_string(),
            ),
            auth_cookie_secret: required::<String>("AUTH_COOKIE_SECRET"),
            auth_cookie_prefix: optional::<String>(
                "AUTH_COOKIE_PREFIX",
                format!("{}_", env!("CARGO_CRATE_NAME").to_lowercase()),
            ),
        }
    }
}

pub static ENV: LazyLock<Env> = LazyLock::new(Env::load);
