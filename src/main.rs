mod auth;
mod config;
mod db;
mod error;
mod models;
mod routes;

use axum::{
    Router,
    extract::FromRef,
    response::Redirect,
    routing::{get, post, put},
};
use axum_extra::extract::cookie::Key;
use color_eyre::eyre::Result;
use config::Config;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub cookie_key: Key,
}

impl FromRef<AppState> for Key {
    fn from_ref(state: &AppState) -> Self {
        state.cookie_key.clone()
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Arc::new(Config::from_env()?);
    let pool = db::init_pool(&config.database_url).await?;
    let cookie_key = Key::from(&config.cookie_secret);

    let state = AppState {
        pool,
        config: Arc::clone(&config),
        cookie_key,
    };

    let app = Router::new()
        .route("/", get(|| async { Redirect::to("/dashboard") }))
        .route("/login", get(routes::auth::login_page).post(routes::auth::login_submit))
        .route("/register", get(routes::auth::register_page).post(routes::auth::register_submit))
        .route("/logout", post(routes::auth::logout))
        .route("/dashboard", get(routes::assets::dashboard))
        .route("/assets", post(routes::assets::create_asset_form))
        .route("/assets/{id}/update", post(routes::assets::update_asset_form))
        .route("/assets/{id}/delete", post(routes::assets::delete_asset_form))
        .route(
            "/api/assets",
            get(routes::assets::api_list_assets).post(routes::assets::api_create_asset),
        )
        .route(
            "/api/assets/{id}",
            put(routes::assets::api_update_asset).delete(routes::assets::api_delete_asset),
        )
        .with_state(state);

    let listener = TcpListener::bind(&config.server_addr).await?;
    tracing::info!("Servidor rodando em http://{}", config.server_addr);

    axum::serve(listener, app).await?;
    Ok(())
}