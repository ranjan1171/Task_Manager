use std::collections::HashSet;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use chrono::{DateTime, Utc};
use rand::Rng;
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::{authenticate, create_jwt, hash_password, hash_value, require_admin, verify_password},
    db::{row_to_task, TASK_SELECT_SQL},
    error::AppError,
    models::{
        is_valid_priority, is_valid_status, AssignRequest, AssignResponse, CacheMeta,
        CreateTaskRequest, CreateTaskResponse, EmailLogQuery, EmailLogView, LoginRequest,
        LoginResponse, MyTasksResponse, SeedResponse, Task, TaskListResponse, TaskSummary,
        UpdateTaskRequest, UserView, VerifyRequest, VerifyResponse,
    },
    AppState,
};

pub async fn health() -> &'static str {
    "task-manager-api is running"
}

pub async fn seed_users(State(state): State<AppState>) -> Result<Json<SeedResponse>, AppError> {
    let now = Utc::now().to_rfc3339();
    let password = "Password123!";

    for (name, email, role) in [
        ("Admin User", "admin@example.com", "admin"),
        ("James Bond", "jamesbond@example.com", "staff"),
    ] {
        let existing = sqlx::query("SELECT id FROM users WHERE email = ?")
            .bind(email)
            .fetch_optional(&state.db)
            .await?;
        if existing.is_none() {
            let hashed = hash_password(password)?;
            sqlx::query(
                "INSERT INTO users (id, full_name, email, hashed_password, role, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(name)
            .bind(email)
            .bind(&hashed)
            .bind(role)
            .bind(&now)
            .bind(&now)
            .execute(&state.db)
            .await?;
        }
    }

    Ok(Json(SeedResponse {
        admin_email: "admin@example.com".to_string(),
        staff_email: "jamesbond@example.com".to_string(),
        default_password: password.to_string(),
    }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let normalized_email = input.email.trim().to_lowercase();
    let user = sqlx::query("SELECT id, email, hashed_password FROM users WHERE email = ?")
        .bind(&normalized_email)
        .fetch_optional(&state.db)
        .await?;

    let Some(user) = user else {
        return Err(AppError::unauthorized("Invalid email or password"));
    };

    let stored_hash: String = user.try_get("hashed_password")?;
    if !verify_password(&input.password, &stored_hash) {
        return Err(AppError::unauthorized("Invalid email or password"));
    }

    let user_id: String = user.try_get("id")?;
    let email: String = user.try_get("email")?;
    let code = {
        let mut rng = rand::thread_rng();
        format!("{:06}", rng.gen_range(0..1_000_000))
    };

    let challenge_id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let expires = now + chrono::Duration::minutes(5);

    sqlx::query(
        "INSERT INTO login_challenges (id, user_id, code_hash, expires_at, used, created_at) VALUES (?, ?, ?, ?, 0, ?)",
    )
    .bind(&challenge_id)
    .bind(&user_id)
    .bind(hash_value(&code))
    .bind(expires.to_rfc3339())
    .bind(now.to_rfc3339())
    .execute(&state.db)
    .await?;

    let body = format!("Your verification code is: {code} (expires in 5 minutes)");
    sqlx::query(
        "INSERT INTO email_logs (id, recipient, subject, body, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&email)
    .bind("Your login verification code")
    .bind(&body)
    .bind(now.to_rfc3339())
    .execute(&state.db)
    .await?;

    println!("[DEV EMAIL] To: {email} | {body}");

    Ok(Json(LoginResponse {
        message: "2FA code sent. Retrieve it from GET /dev/email-logs/latest".to_string(),
        login_challenge_id: challenge_id,
    }))
}

pub async fn latest_email_log(
    State(state): State<AppState>,
    Query(query): Query<EmailLogQuery>,
) -> Result<Json<EmailLogView>, AppError> {
    if state.app_env == "production" {
        return Err(AppError::not_found("Not found"));
    }

    let filter_email = query
        .email
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty());

    let row = if let Some(recipient) = filter_email {
        sqlx::query(
            "SELECT recipient, subject, body, created_at FROM email_logs WHERE recipient = ? ORDER BY created_at DESC LIMIT 1",
        )
        .bind(recipient)
        .fetch_optional(&state.db)
        .await?
    } else {
        sqlx::query(
            "SELECT recipient, subject, body, created_at FROM email_logs ORDER BY created_at DESC LIMIT 1",
        )
        .fetch_optional(&state.db)
        .await?
    };

    let Some(row) = row else {
        return Err(AppError::not_found("No email logs found"));
    };

    Ok(Json(EmailLogView {
        recipient: row.try_get("recipient")?,
        subject: row.try_get("subject")?,
        body: row.try_get("body")?,
        created_at: row.try_get("created_at")?,
    }))
}

pub async fn verify_2fa(
    State(state): State<AppState>,
    Json(input): Json<VerifyRequest>,
) -> Result<Json<VerifyResponse>, AppError> {
    let challenge_id = input.login_challenge_id.trim();
    let code = input.code.trim();

    let row = sqlx::query(
        "SELECT c.user_id, c.code_hash, c.expires_at, c.used, u.email, u.role
         FROM login_challenges c
         JOIN users u ON u.id = c.user_id
         WHERE c.id = ?",
    )
    .bind(challenge_id)
    .fetch_optional(&state.db)
    .await?;

    let Some(row) = row else {
        return Err(AppError::unauthorized("Invalid challenge"));
    };

    let used: i64 = row.try_get("used")?;
    let expected_hash: String = row.try_get("code_hash")?;
    let expires_raw: String = row.try_get("expires_at")?;
    let expiry = DateTime::parse_from_rfc3339(&expires_raw)
        .map_err(|_| AppError::internal("Invalid expiry timestamp"))?;

    if used != 0 {
        return Err(AppError::unauthorized(
            "Verification code has already been used",
        ));
    }
    if Utc::now() > expiry {
        return Err(AppError::unauthorized("Verification code has expired"));
    }
    if hash_value(code) != expected_hash {
        return Err(AppError::unauthorized("Incorrect verification code"));
    }

    // Mark the challenge used atomically before issuing the token to prevent replay.
    let update = sqlx::query("UPDATE login_challenges SET used = 1 WHERE id = ? AND used = 0")
        .bind(challenge_id)
        .execute(&state.db)
        .await?;
    if update.rows_affected() != 1 {
        return Err(AppError::unauthorized(
            "Verification code has already been used",
        ));
    }

    let user_id: String = row.try_get("user_id")?;
    let email: String = row.try_get("email")?;
    let role: String = row.try_get("role")?;
    let token = create_jwt(&user_id, &email, &role, &state.jwt_secret)?;

    Ok(Json(VerifyResponse {
        access_token: token,
        token_type: "Bearer".to_string(),
        expires_in: 8 * 60 * 60,
        user: UserView { email, role },
    }))
}

pub async fn create_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<CreateTaskResponse>), AppError> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_admin(&claims)?;

    let title = input.title.trim();
    if title.is_empty() {
        return Err(AppError::bad_request("Title is required"));
    }

    let priority = input.priority.trim().to_lowercase();
    if !is_valid_priority(&priority) {
        return Err(AppError::bad_request(
            "Priority must be low, medium, or high",
        ));
    }

    let status = input
        .status
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_else(|| "todo".to_string());
    if !is_valid_status(&status) {
        return Err(AppError::bad_request(
            "Status must be todo, in_progress, or done",
        ));
    }

    let description = input.description.unwrap_or_default().trim().to_string();
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO tasks (id, title, description, status, priority, created_by_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(title)
    .bind(&description)
    .bind(&status)
    .bind(&priority)
    .bind(&claims.sub)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await?;

    let task = Task {
        id: id.clone(),
        title: title.to_string(),
        description,
        status,
        priority,
        created_by_id: claims.sub,
        assigned_to_id: None,
        assigned_to: None,
        created_at: now.clone(),
        updated_at: now,
    };

    Ok((
        StatusCode::CREATED,
        Json(CreateTaskResponse {
            id,
            message: "Task created".to_string(),
            task,
        }),
    ))
}

pub async fn list_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<TaskListResponse>, AppError> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_admin(&claims)?;

    let sql = format!("{TASK_SELECT_SQL} ORDER BY t.created_at ASC");
    let rows = sqlx::query(&sql).fetch_all(&state.db).await?;
    let tasks = rows
        .iter()
        .map(row_to_task)
        .collect::<Result<Vec<Task>, AppError>>()?;

    Ok(Json(TaskListResponse { tasks }))
}

pub async fn assign_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<AssignRequest>,
) -> Result<Json<AssignResponse>, AppError> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_admin(&claims)?;

    if input.task_ids.is_empty() {
        return Err(AppError::bad_request("At least one task ID is required"));
    }

    let assignee_email = input.assignee_email.trim().to_lowercase();
    let user = sqlx::query("SELECT id, email FROM users WHERE email = ? AND role = 'staff'")
        .bind(&assignee_email)
        .fetch_optional(&state.db)
        .await?;
    let Some(user) = user else {
        return Err(AppError::not_found("Staff user not found"));
    };

    let target_user_id: String = user.try_get("id")?;
    let target_email: String = user.try_get("email")?;
    let now = Utc::now().to_rfc3339();

    let mut tx = state.db.begin().await?;
    let mut affected_users = HashSet::new();
    affected_users.insert(target_user_id.clone());

    for task_id in &input.task_ids {
        let existing = sqlx::query("SELECT assigned_to_id FROM tasks WHERE id = ?")
            .bind(task_id)
            .fetch_optional(&mut *tx)
            .await?;
        let Some(existing) = existing else {
            return Err(AppError::not_found(format!("Task {task_id} not found")));
        };

        if let Some(previous_assignee) = existing.try_get::<Option<String>, _>("assigned_to_id")? {
            affected_users.insert(previous_assignee);
        }

        sqlx::query("UPDATE tasks SET assigned_to_id = ?, updated_at = ? WHERE id = ?")
            .bind(&target_user_id)
            .bind(&now)
            .bind(task_id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;

    {
        let mut cache = state.cache.lock().await;
        for uid in &affected_users {
            cache.remove(uid);
        }
    }

    Ok(Json(AssignResponse {
        message: "Tasks assigned".to_string(),
        assigned_count: input.task_ids.len(),
        assignee_email: target_email,
    }))
}

pub async fn update_task(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(task_id): Path<String>,
    Json(input): Json<UpdateTaskRequest>,
) -> Result<Json<Task>, AppError> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    require_admin(&claims)?;

    let existing_sql = format!("{TASK_SELECT_SQL} WHERE t.id = ?");
    let existing_row = sqlx::query(&existing_sql)
        .bind(&task_id)
        .fetch_optional(&state.db)
        .await?;
    let Some(existing_row) = existing_row else {
        return Err(AppError::not_found(format!("Task {task_id} not found")));
    };
    let existing = row_to_task(&existing_row)?;

    let title = match input.title {
        Some(raw) => {
            let trimmed = raw.trim().to_string();
            if trimmed.is_empty() {
                return Err(AppError::bad_request("Title cannot be empty"));
            }
            trimmed
        }
        None => existing.title,
    };

    let description = input
        .description
        .map(|d| d.trim().to_string())
        .unwrap_or(existing.description);

    let status = match input.status {
        Some(raw) => {
            let normalized = raw.trim().to_lowercase();
            if !is_valid_status(&normalized) {
                return Err(AppError::bad_request(
                    "Status must be todo, in_progress, or done",
                ));
            }
            normalized
        }
        None => existing.status,
    };

    let priority = match input.priority {
        Some(raw) => {
            let normalized = raw.trim().to_lowercase();
            if !is_valid_priority(&normalized) {
                return Err(AppError::bad_request(
                    "Priority must be low, medium, or high",
                ));
            }
            normalized
        }
        None => existing.priority,
    };

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE tasks SET title = ?, description = ?, status = ?, priority = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&title)
    .bind(&description)
    .bind(&status)
    .bind(&priority)
    .bind(&now)
    .bind(&task_id)
    .execute(&state.db)
    .await?;

    if let Some(assignee_id) = existing.assigned_to_id.as_ref() {
        state.cache.lock().await.remove(assignee_id);
    }

    let updated_row = sqlx::query(&existing_sql)
        .bind(&task_id)
        .fetch_one(&state.db)
        .await?;
    Ok(Json(row_to_task(&updated_row)?))
}

pub async fn view_my_tasks(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<MyTasksResponse>, AppError> {
    let claims = authenticate(&headers, &state.jwt_secret)?;
    let cached = state.cache.lock().await.get(&claims.sub).cloned();

    let (tasks, hit) = if let Some(tasks) = cached {
        (tasks, true)
    } else {
        let sql = format!("{TASK_SELECT_SQL} WHERE t.assigned_to_id = ? ORDER BY t.created_at ASC");
        let rows = sqlx::query(&sql)
            .bind(&claims.sub)
            .fetch_all(&state.db)
            .await?;
        let tasks = rows
            .iter()
            .map(row_to_task)
            .collect::<Result<Vec<Task>, AppError>>()?;
        state
            .cache
            .lock()
            .await
            .insert(claims.sub.clone(), tasks.clone());
        (tasks, false)
    };

    Ok(Json(MyTasksResponse {
        user: UserView {
            email: claims.email,
            role: claims.role,
        },
        summary: TaskSummary {
            total_assigned_tasks: tasks.len(),
        },
        tasks,
        cache: CacheMeta { hit },
    }))
}
