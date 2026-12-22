use crate::{
    structs::{
        app_state::AppState,
        database::Database,
        prometheus::{ACTIVE_GAME_COUNTER, CONNECTED_CLIENTS, init_metrics},
        telemetry::Telemetry,
    },
    util::{card_loader::load_cards, logs::init_logger},
};
use axum::{
    Router,
    routing::{any, get, post},
};
use dashmap::DashMap;
use dotenv::dotenv;
use semver::Version;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::{info};

mod route;
mod structs;
mod util;

pub const SERVER_VERSION: Version = Version::new(2, 0, 0);

#[tokio::main]
async fn main() {
    dotenv().ok();
    
    let _guards = init_logger();

    info!("[app] Booting up...");

    init_metrics();

    let database = Database::new().await.unwrap();

    let shared_state = Arc::new(AppState {
        games: DashMap::new(),
        cards: Arc::new(RwLock::new(load_cards())),
        telemetry: Telemetry::new(database),
    });

    let mut app = Router::new()
        .route("/lobby/{join_code}", get(route::check::handler))
        .route("/lobby/{join_code}/ws", any(route::connect::handler))
        .route("/lobby", post(route::create::handler))
        .route("/metrics", get(route::metrics::handler))
        .with_state(shared_state)
        .layer(TraceLayer::new_for_http());

    if cfg!(debug_assertions) {
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);

        app = app.layer(cors);
    }

    let address = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    info!("[app] Server running on {}", address);
    axum::serve(listener, app).await.unwrap();
}
