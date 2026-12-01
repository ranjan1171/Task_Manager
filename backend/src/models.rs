use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: String,
    pub created_by_id: String,
    pub assigned_to_id: Option<String>,
    pub assigned_to: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserView {
    pub email: String,
    pub role: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SeedResponse {
    pub admin_email: String,
    pub staff_email: String,
    pub default_password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub message: String,
    pub login_challenge_id: String,
}

#[derive(Debug, Deserialize)]
pub struct VerifyRequest {
    pub login_challenge_id: String,
    pub code: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VerifyResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: UserView,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: Option<String>,
    pub priority: String,
    pub status: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTaskResponse {
    pub id: String,
    pub message: String,
    pub task: Task,
}

#[derive(Debug, Deserialize)]
pub struct AssignRequest {
    pub task_ids: Vec<String>,
    pub assignee_email: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AssignResponse {
    pub message: String,
    pub assigned_count: usize,
    pub assignee_email: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub priority: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskListResponse {
    pub tasks: Vec<Task>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskSummary {
    pub total_assigned_tasks: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CacheMeta {
    pub hit: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MyTasksResponse {
    pub user: UserView,
    pub tasks: Vec<Task>,
    pub summary: TaskSummary,
    pub cache: CacheMeta,
}

#[derive(Debug, Deserialize)]
pub struct EmailLogQuery {
    pub email: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmailLogView {
    pub recipient: String,
    pub subject: String,
    pub body: String,
    pub created_at: String,
}

pub fn is_valid_priority(priority: &str) -> bool {
    matches!(priority, "low" | "medium" | "high")
}

pub fn is_valid_status(status: &str) -> bool {
    matches!(status, "todo" | "in_progress" | "done")
}
