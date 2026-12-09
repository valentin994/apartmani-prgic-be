use prgic_backend::app;
use prgic_backend::cron;
use prgic_backend::state::AppState;
use tower_sessions_sqlx_store::SqliteStore;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite.db".to_string());
    let state = AppState::new(&database_url).await?;
    let session_store = SqliteStore::new(state.db.clone());
    session_store.migrate().await?;
    sqlx::migrate!()
        .run(&state.db)
        .await
        .expect("Failed migration");

    tokio::spawn(cron::calendar_sync::run_calendar_sync(state.clone()));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, app(state, session_store)).await?;
    Ok(())
}
