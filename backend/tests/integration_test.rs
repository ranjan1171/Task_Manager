use axum::{
    body::{to_bytes, Body},
    http::{header, Method, Request, StatusCode},
    Router,
};
use chrono::{Duration, Utc};
use serde_json::{json, Value};
use task_manager_api::{build_router, db::init_pool, AppState};
use tower::ServiceExt;

async fn setup_test_app(app_env: &str) -> (Router, AppState) {
    let pool = init_pool("sqlite::memory:", 1)
        .await
        .expect("in-memory sqlite pool");
    let state = AppState::new(pool, "test-jwt-secret", app_env);
    let router = build_router(state.clone(), "http://localhost:5173");
    (router, state)
}

async fn json_request(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(bearer) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {bearer}"));
    }
    let req_body = if let Some(payload) = body {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
        Body::from(payload.to_string())
    } else {
        Body::empty()
    };

    let response = app
        .clone()
        .oneshot(builder.body(req_body).expect("valid request"))
        .await
        .expect("router response");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body bytes");
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, parsed)
}

fn extract_six_digit_code(email_body: &str) -> String {
    email_body
        .split_whitespace()
        .find(|token| token.len() == 6 && token.chars().all(|c| c.is_ascii_digit()))
        .expect("six-digit verification code in email body")
        .to_string()
}

async fn authenticate_user(app: &Router, email: &str, password: &str) -> String {
    let (status, login_res) = json_request(
        app,
        Method::POST,
        "/auth/login",
        None,
        Some(json!({ "email": email, "password": password })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(login_res.get("access_token").is_none());
    let challenge_id = login_res["login_challenge_id"]
        .as_str()
        .expect("login_challenge_id")
        .to_string();

    let (log_status, log_res) = json_request(
        app,
        Method::GET,
        &format!("/dev/email-logs/latest?email={email}"),
        None,
        None,
    )
    .await;
    assert_eq!(log_status, StatusCode::OK);
    let code = extract_six_digit_code(log_res["body"].as_str().expect("email body"));

    let (verify_status, verify_res) = json_request(
        app,
        Method::POST,
        "/auth/verify-2fa",
        None,
        Some(json!({ "login_challenge_id": challenge_id, "code": code })),
    )
    .await;
    assert_eq!(verify_status, StatusCode::OK);
    verify_res["access_token"]
        .as_str()
        .expect("access_token")
        .to_string()
}

#[tokio::test]
async fn seed_users_creates_admin_and_james_bond_idempotently() {
    let (app, state) = setup_test_app("development").await;

    let (status1, body1) = json_request(&app, Method::POST, "/seed/users", None, None).await;
    assert_eq!(status1, StatusCode::OK);
    assert_eq!(body1["admin_email"], "admin@example.com");
    assert_eq!(body1["staff_email"], "jamesbond@example.com");

    let (status2, _) = json_request(&app, Method::POST, "/seed/users", None, None).await;
    assert_eq!(status2, StatusCode::OK);

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&state.db)
        .await
        .expect("user count");
    assert_eq!(count.0, 2);
}

#[tokio::test]
async fn login_creates_challenge_without_jwt_and_hashes_code() {
    let (app, state) = setup_test_app("development").await;
    json_request(&app, Method::POST, "/seed/users", None, None).await;

    let (status, login_res) = json_request(
        &app,
        Method::POST,
        "/auth/login",
        None,
        Some(json!({ "email": "admin@example.com", "password": "Password123!" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(login_res.get("access_token").is_none());
    let challenge_id = login_res["login_challenge_id"]
        .as_str()
        .expect("login_challenge_id");

    let (log_status, log_res) =
        json_request(&app, Method::GET, "/dev/email-logs/latest", None, None).await;
    assert_eq!(log_status, StatusCode::OK);
    let code = extract_six_digit_code(log_res["body"].as_str().expect("email body"));

    let row: (String,) = sqlx::query_as("SELECT code_hash FROM login_challenges WHERE id = ?")
        .bind(challenge_id)
        .fetch_one(&state.db)
        .await
        .expect("challenge row");
    assert_ne!(row.0, code);
}

#[tokio::test]
async fn verify_2fa_rejects_wrong_expired_and_reused_codes() {
    let (app, state) = setup_test_app("development").await;
    json_request(&app, Method::POST, "/seed/users", None, None).await;

    let (_, login_res) = json_request(
        &app,
        Method::POST,
        "/auth/login",
        None,
        Some(json!({ "email": "admin@example.com", "password": "Password123!" })),
    )
    .await;
    let challenge_id = login_res["login_challenge_id"]
        .as_str()
        .expect("challenge_id")
        .to_string();

    let (_, log_res) = json_request(&app, Method::GET, "/dev/email-logs/latest", None, None).await;
    let valid_code = extract_six_digit_code(log_res["body"].as_str().expect("email body"));
    let wrong_code = if valid_code == "000000" {
        "111111"
    } else {
        "000000"
    };

    // Wrong code must fail
    let (wrong_status, _) = json_request(
        &app,
        Method::POST,
        "/auth/verify-2fa",
        None,
        Some(json!({ "login_challenge_id": challenge_id, "code": wrong_code })),
    )
    .await;
    assert_eq!(wrong_status, StatusCode::UNAUTHORIZED);

    // Valid code succeeds once
    let (ok_status, verify_res) = json_request(
        &app,
        Method::POST,
        "/auth/verify-2fa",
        None,
        Some(json!({ "login_challenge_id": challenge_id, "code": valid_code })),
    )
    .await;
    assert_eq!(ok_status, StatusCode::OK);
    assert!(verify_res["access_token"].as_str().is_some());

    // Reusing the same code must fail
    let (reuse_status, _) = json_request(
        &app,
        Method::POST,
        "/auth/verify-2fa",
        None,
        Some(json!({ "login_challenge_id": challenge_id, "code": valid_code })),
    )
    .await;
    assert_eq!(reuse_status, StatusCode::UNAUTHORIZED);

    // Expired challenge must fail
    let (_, login_res2) = json_request(
        &app,
        Method::POST,
        "/auth/login",
        None,
        Some(json!({ "email": "admin@example.com", "password": "Password123!" })),
    )
    .await;
    let expired_id = login_res2["login_challenge_id"]
        .as_str()
        .expect("challenge_id");
    let (_, log_res2) = json_request(&app, Method::GET, "/dev/email-logs/latest", None, None).await;
    let code2 = extract_six_digit_code(log_res2["body"].as_str().expect("email body"));

    let past = (Utc::now() - Duration::minutes(10)).to_rfc3339();
    sqlx::query("UPDATE login_challenges SET expires_at = ? WHERE id = ?")
        .bind(past)
        .bind(expired_id)
        .execute(&state.db)
        .await
        .expect("expire challenge");

    let (expired_status, _) = json_request(
        &app,
        Method::POST,
        "/auth/verify-2fa",
        None,
        Some(json!({ "login_challenge_id": expired_id, "code": code2 })),
    )
    .await;
    assert_eq!(expired_status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn full_workflow_rbac_five_tasks_three_assigned_and_caching() {
    let (app, _) = setup_test_app("development").await;
    json_request(&app, Method::POST, "/seed/users", None, None).await;

    let admin_token = authenticate_user(&app, "admin@example.com", "Password123!").await;

    // Create 5 tasks as Admin
    let mut created_ids = Vec::new();
    for (idx, priority) in ["high", "medium", "low", "high", "medium"]
        .iter()
        .enumerate()
    {
        let (status, created) = json_request(
            &app,
            Method::POST,
            "/tasks",
            Some(&admin_token),
            Some(json!({
                "title": format!("Task {}", idx + 1),
                "description": format!("Description {}", idx + 1),
                "priority": priority
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        created_ids.push(created["id"].as_str().expect("task id").to_string());
    }
    assert_eq!(created_ids.len(), 5);

    // Assign exactly 3 tasks to James Bond
    let (assign_status, assign_res) = json_request(
        &app,
        Method::POST,
        "/tasks/assign",
        Some(&admin_token),
        Some(json!({
            "assignee_email": "jamesbond@example.com",
            "task_ids": &created_ids[0..3]
        })),
    )
    .await;
    assert_eq!(assign_status, StatusCode::OK);
    assert_eq!(assign_res["assigned_count"], 3);

    // Authenticate as James Bond
    let bond_token = authenticate_user(&app, "jamesbond@example.com", "Password123!").await;

    // James Bond must get 403 Forbidden when creating or assigning tasks
    let (forbidden_create, _) = json_request(
        &app,
        Method::POST,
        "/tasks",
        Some(&bond_token),
        Some(json!({
            "title": "Unauthorized task",
            "description": "Blocked",
            "priority": "low"
        })),
    )
    .await;
    assert_eq!(forbidden_create, StatusCode::FORBIDDEN);

    let (forbidden_assign, _) = json_request(
        &app,
        Method::POST,
        "/tasks/assign",
        Some(&bond_token),
        Some(json!({
            "assignee_email": "jamesbond@example.com",
            "task_ids": [&created_ids[3]]
        })),
    )
    .await;
    assert_eq!(forbidden_assign, StatusCode::FORBIDDEN);

    // First call: cache.hit = false, 3 assigned tasks
    let (view_status1, view1) = json_request(
        &app,
        Method::GET,
        "/tasks/view-my-tasks",
        Some(&bond_token),
        None,
    )
    .await;
    assert_eq!(view_status1, StatusCode::OK);
    assert_eq!(view1["user"]["email"], "jamesbond@example.com");
    assert_eq!(view1["user"]["role"], "staff");
    assert_eq!(view1["summary"]["total_assigned_tasks"], 3);
    assert_eq!(view1["tasks"].as_array().expect("tasks array").len(), 3);
    assert_eq!(view1["cache"]["hit"], false);

    // Second call: cache.hit = true
    let (view_status2, view2) = json_request(
        &app,
        Method::GET,
        "/tasks/view-my-tasks",
        Some(&bond_token),
        None,
    )
    .await;
    assert_eq!(view_status2, StatusCode::OK);
    assert_eq!(view2["summary"]["total_assigned_tasks"], 3);
    assert_eq!(view2["cache"]["hit"], true);

    // Update one of James Bond's tasks -> invalidates cache
    let (patch_status, updated) = json_request(
        &app,
        Method::PATCH,
        &format!("/tasks/{}", created_ids[0]),
        Some(&admin_token),
        Some(json!({ "status": "in_progress" })),
    )
    .await;
    assert_eq!(patch_status, StatusCode::OK);
    assert_eq!(updated["status"], "in_progress");

    // Next view-my-tasks must miss cache and reflect updated status
    let (view_status3, view3) = json_request(
        &app,
        Method::GET,
        "/tasks/view-my-tasks",
        Some(&bond_token),
        None,
    )
    .await;
    assert_eq!(view_status3, StatusCode::OK);
    assert_eq!(view3["cache"]["hit"], false);
    assert_eq!(view3["tasks"][0]["status"], "in_progress");
}

#[tokio::test]
async fn assign_tasks_rolls_back_on_missing_task_and_rejects_empty_list() {
    let (app, state) = setup_test_app("development").await;
    json_request(&app, Method::POST, "/seed/users", None, None).await;
    let admin_token = authenticate_user(&app, "admin@example.com", "Password123!").await;

    let (empty_status, _) = json_request(
        &app,
        Method::POST,
        "/tasks/assign",
        Some(&admin_token),
        Some(json!({ "assignee_email": "jamesbond@example.com", "task_ids": [] })),
    )
    .await;
    assert_eq!(empty_status, StatusCode::BAD_REQUEST);

    let (_, created) = json_request(
        &app,
        Method::POST,
        "/tasks",
        Some(&admin_token),
        Some(json!({ "title": "Valid task", "priority": "high" })),
    )
    .await;
    let valid_id = created["id"].as_str().expect("task id");

    // One valid ID + one nonexistent ID must roll back completely
    let (missing_status, _) = json_request(
        &app,
        Method::POST,
        "/tasks/assign",
        Some(&admin_token),
        Some(json!({
            "assignee_email": "jamesbond@example.com",
            "task_ids": [valid_id, "nonexistent-task-id"]
        })),
    )
    .await;
    assert_eq!(missing_status, StatusCode::NOT_FOUND);

    let row: (Option<String>,) = sqlx::query_as("SELECT assigned_to_id FROM tasks WHERE id = ?")
        .bind(valid_id)
        .fetch_one(&state.db)
        .await
        .expect("task row");
    assert_eq!(row.0, None);
}

#[tokio::test]
async fn dev_email_log_endpoint_disabled_in_production() {
    let (app, _) = setup_test_app("production").await;
    json_request(&app, Method::POST, "/seed/users", None, None).await;
    json_request(
        &app,
        Method::POST,
        "/auth/login",
        None,
        Some(json!({ "email": "admin@example.com", "password": "Password123!" })),
    )
    .await;

    let (status, _) = json_request(&app, Method::GET, "/dev/email-logs/latest", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
