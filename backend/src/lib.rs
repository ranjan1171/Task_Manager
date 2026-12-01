pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod handlers;
pub mod models;

use std::{collections::HashMap, sync::Arc};

use axum::{
    http::{
        header::{AUTHORIZATION, CONTENT_TYPE},
        HeaderValue, Method,
    },
    routing::{get, patch, post},
    Router,
};
use sqlx::SqlitePool;
use tokio::sync::Mutex;
use tower_http::{
    cors::{AllowOrigin, Any, CorsLayer},
    trace::TraceLayer,
};

use crate::models::Task;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub jwt_secret: String,
    pub app_env: String,
    pub cache: Arc<Mutex<HashMap<String, Vec<Task>>>>,
}

impl AppState {
    pub fn new(db: SqlitePool, jwt_secret: impl Into<String>, app_env: impl Into<String>) -> Self {
        Self {
            db,
            jwt_secret: jwt_secret.into(),
            app_env: app_env.into(),
            cache: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

pub fn build_router(state: AppState, frontend_origin: &str) -> Router {
    let cors = build_cors_layer(frontend_origin);

    Router::new()
        .route("/health", get(handlers::health))
        .route("/seed/users", post(handlers::seed_users))
        .route("/auth/login", post(handlers::login))
        .route("/dev/email-logs/latest", get(handlers::latest_email_log))
        .route("/auth/verify-2fa", post(handlers::verify_2fa))
        .route("/tasks", get(handlers::list_tasks).post(handlers::create_task))
        .route("/tasks/assign", post(handlers::assign_tasks))
        .route("/tasks/view-my-tasks", get(handlers::view_my_tasks))
        .route("/tasks/:id", patch(handlers::update_task))
        .with_state(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}

fn build_cors_layer(frontend_origin: &str) -> CorsLayer {
    let base = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE]);

    let trimmed = frontend_origin.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return base.allow_origin(Any);
    }

    let origins: Vec<HeaderValue> = trimmed
        .split(',')
        .filter_map(|origin| HeaderValue::from_str(origin.trim()).ok())
        .collect();

    if origins.is_empty() {
        base.allow_origin(Any)
    } else {
        base.allow_origin(AllowOrigin::list(origins))
    }
}
