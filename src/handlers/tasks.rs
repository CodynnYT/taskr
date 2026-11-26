use axum::{
    extract::{Path, State},   // State is the extractor for shared data.
    http::StatusCode,
    Json,
};
use crate::error::AppError;
use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;
use crate::visitor::Visitor;
// fn internal (err: sqlx::Error) -> StatusCode {
//     eprintln!("database error: {err}");
//     StatusCode::INTERNAL_SERVER_ERROR
// }

fn check_title(title: &str) -> Result<(), AppError> {
    let length = title.trim().chars().count();

    if length == 0 || length > 200 {
        return Err(AppError::Validation("title must be 1 to 200 characters".to_string()));
    }

    Ok(())
}

// CREATE.
// Two extractors: State gives us the shared data, Json gives us the body.
// State comes first, the body extractor comes last. That ordering rule again.
pub async fn create(
    visitor: Visitor,
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>
) -> Result<(StatusCode, Json<Task>), AppError> {
    check_title(&payload.title)?;

    let task = sqlx::query_as::<_, Task> (
        "INSERT INTO tasks (title, owner_id) VALUES ($1, $2) RETURNING id, title, done",
    )
        .bind(payload.title.trim())
        .bind(visitor.0)
        .fetch_one(&state.db)
        .await?;

    Ok((StatusCode::CREATED, Json(task)))
}

// READ ALL.
// Same signature as chapter six, but the tasks come from state now instead of
// being rebuilt on every request. That one change is the whole difference
// between a demo and an application.
pub async fn list(visitor: Visitor, State(state): State<AppState>) -> Result<Json<Vec<Task>>, AppError> {

    let tasks = sqlx::query_as::<_, Task> (
        "SELECT id, title, done FROM tasks WHERE owner_id = $1 ORDER BY id"
    )
        .bind(visitor.0)
        .fetch_all(&state.db)
        .await?;

    Ok(Json(tasks))
}

// READ ONE.
pub async fn get_one(
    visitor: Visitor,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Task>, AppError> {
    let task = sqlx::query_as::<_, Task> (
        "SELECT id, title, done FROM tasks WHERE id = $1 AND owner_id = $2"
    )
        .bind(id)
        .bind(visitor.0)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(task))
}

// UPDATE.
// PATCH means partial update, which is why UpdateTask used Option fields.
pub async fn update(
    visitor: Visitor,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, AppError> {
    if let Some(title) = &payload.title {
        check_title(title)?;
    }

    let task = sqlx::query_as::<_, Task> (
        "UPDATE tasks
            SET title = COALESCE($1, title),
                done = COALESCE($2, done)
            WHERE id = $3 AND owner_id = $4
            RETURNING id, title, done
            "
    )
        .bind(payload.title)
        .bind(payload.done)
        .bind(id)
        .bind(visitor.0)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(task))
}

// DELETE.
// Returning a bare StatusCode is fine. Axum makes a response with no body.
pub async fn delete(
    visitor: Visitor,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM tasks WHERE id = $1 AND owner_id = $2")
        .bind(id)
        .bind(visitor.0)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        Err(AppError::NotFound)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
