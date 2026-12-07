use std::sync::Arc;

use crate::{
    auth::{self, service::AuthService},
    config::env::ENV,
    home,
    openapi::initializer::loco_openapi_initializer,
};
use async_trait::async_trait;
use axum::Router;
use axum_extra::extract::cookie::Key;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::Queue,
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    environment::Environment,
    task::Tasks,
    Result,
};
use sha2::{Digest, Sha512};

// #[allow(unused_imports)]
// use crate::{controllers, tasks};

pub struct App;
#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self>(mode, environment, config).await
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![loco_openapi_initializer()])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes() // controller routes below
            .add_route(home::controller::routes())
            .add_route(auth::controller::routes())
    }

    async fn after_routes(router: Router, _ctx: &AppContext) -> Result<Router> {
        let auth = Arc::new(AuthService::new().await?);
        // Derive a 64-byte cookie key from the secret via SHA-512.
        // cookie::Key::from requires exactly 64 bytes.
        let key_bytes = Sha512::digest(ENV.auth_cookie_secret.as_bytes());
        let cookie_key = Key::from(key_bytes.as_slice());
        Ok(router
            .layer(axum::Extension(auth))
            .layer(axum::Extension(cookie_key)))
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &Queue) -> Result<()> {
        Ok(())
    }

    #[allow(unused_variables)]
    fn register_tasks(tasks: &mut Tasks) {
        // tasks-inject (do not remove)
    }
}
