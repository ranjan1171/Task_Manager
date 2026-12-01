use task_manager_api::{build_router, config::Config, db::init_pool, AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_env_filter("info").init();

    let config = Config::from_env();
    let pool = init_pool(&config.database_url, 5).await?;
    let state = AppState::new(pool, &config.jwt_secret, &config.app_env);
    let app = build_router(state, &config.frontend_origin);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", config.port)).await?;
    tracing::info!("API listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
