// Every module has to be declared at the crate root, or Rust won't compile
// the file at all. These five lines are what turn our folders into modules.
mod handlers;
mod models;
mod routes;
mod state;
mod error;
mod middlewares;
mod visitor;
mod config;

use std::sync::Arc;
use state::AppState;
use std::time::Duration;
use sqlx::postgres::PgPoolOptions;
use crate::config::Config;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "taskr=debug,tower_http=debug,sqlx=warn".into())
        )
        .init();

    let config = Arc::new(Config::from_env());

    let db = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await
        .expect("could not connect to postgres. is the service running?");

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("migrations failed");

    let pool = db.clone();

    let state = AppState { db, config: config.clone() };
    let app = routes::app(state);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("taskr running on http://localhost:3000");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();

    pool.close().await;
    tracing::info!("shutdown complete");
}

async fn shutdown_signal()  {
    let ctr_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install ctrl+c handler")
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctr_c => {},
        _ = terminate => {}
    }

    tracing::info!("Shutdown signal received, finishing in-flight requests")
}
