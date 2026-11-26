use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json
};

use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    NotFound,
    Validation(String),
    Internal(String),
    Database(sqlx::Error)
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "not found".to_string()),
            
            AppError::Validation(message) => (StatusCode::UNPROCESSABLE_ENTITY, message),
            
            AppError::Internal(message) => {
                tracing::error!("internal error: {message}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".to_string()
                )
            },
            
            AppError::Database(err) => {
                tracing::error!("database error: {err}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".to_string()
                )
            }
        };

        (status, Json(json!({"error": message}))).into_response()
    }
}
