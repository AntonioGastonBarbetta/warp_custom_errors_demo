use serde::Serialize;
use warp::{http::StatusCode, reject::Reject, reply::Json, Rejection, Reply};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("invalid query parameters")]
    InvalidQuery,
    #[error("division by zero")]
    DivisionByZero,
    #[error("user not found")]
    UserNotFound,
    #[error("internal server error")]
    Internal,
}

impl Reject for AppError {}

#[derive(Serialize)]
struct ErrorResponse<'a> {
    error: &'a str,
}

pub async fn handle_rejection(err: Rejection) -> Result<impl Reply, std::convert::Infallible> {
    let (code, message) = if let Some(app) = err.find::<AppError>() {
        match app {
            AppError::InvalidQuery => (StatusCode::BAD_REQUEST, app.to_string()),
            AppError::DivisionByZero => (StatusCode::BAD_REQUEST, app.to_string()),
            AppError::UserNotFound => (StatusCode::NOT_FOUND, app.to_string()),
            AppError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, app.to_string()),
        }
    } else {
        (StatusCode::INTERNAL_SERVER_ERROR, "internal server error".to_string())
    };
    let json = warp::reply::json(&ErrorResponse { error: &message });
    Ok(warp::reply::with_status(json, code))
}
