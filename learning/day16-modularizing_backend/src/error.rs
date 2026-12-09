use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub enum AppError {
    InvalidInput,
    OrderNotFound,
    InvalidStateTransition,
    DatabaseError,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::InvalidInput => (StatusCode::BAD_REQUEST, "Invalid input"),

            AppError::OrderNotFound => (StatusCode::NOT_FOUND, "Order not found"),

            AppError::InvalidStateTransition => {
                (StatusCode::CONFLICT, "Invalid order state transition")
            }

            AppError::DatabaseError => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
        };

        (status, message).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        eprintln!("Database error: {:?}", error);

        AppError::DatabaseError
    }
}


