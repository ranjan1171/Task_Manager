use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions, SqliteRow},
    Row, SqlitePool,
};

use crate::{error::AppError, models::Task};

pub const TASK_SELECT_SQL: &str = "SELECT t.id, t.title, t.description, t.status, t.priority, t.created_by_id, t.assigned_to_id, u.email AS assigned_to, t.created_at, t.updated_at FROM tasks t LEFT JOIN users u ON u.id = t.assigned_to_id";

pub async fn init_pool(database_url: &str, max_connections: u32) -> Result<SqlitePool, sqlx::Error> {
    let options = database_url
        .parse::<SqliteConnectOptions>()?
        .create_if_missing(true)
        .pragma("foreign_keys", "ON");
    let pool = SqlitePoolOptions::new()
        .max_connections(max_connections)
        .connect_with(options)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

pub fn row_to_task(row: &SqliteRow) -> Result<Task, AppError> {
    Ok(Task {
        id: row.try_get("id")?,
        title: row.try_get("title")?,
        description: row.try_get("description")?,
        status: row.try_get("status")?,
        priority: row.try_get("priority")?,
        created_by_id: row.try_get("created_by_id")?,
        assigned_to_id: row.try_get("assigned_to_id")?,
        assigned_to: row.try_get("assigned_to")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}
