
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post, patch},
};

use serde::{Deserialize, Serialize};

use sqlx::{
    postgres::PgPoolOptions,
    FromRow,
    PgPool,
};

// ============================
// 1. Application State
// ============================

#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

// ============================
// 2. Data Models
// ============================

#[derive(Deserialize)]
struct CreateOrder {
    symbol: String,
    side: String,
    quantity: f64,
}

#[derive(Serialize, FromRow)]
struct Order {
    id: i64,
    symbol: String,
    side: String,
    quantity: f64,
    status: String,
}

#[derive(Deserialize)]
struct UpdateOrderStatus {
    status: String,
}

// ============================
// 3. Custom Errors
// ============================

enum AppError {
    InvalidInput,
    OrderNotFound,
    InvalidStateTransition,
    DatabaseError,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::InvalidInput => (
                StatusCode::BAD_REQUEST,
                "Invalid input",
            ),

            AppError::OrderNotFound => (
                StatusCode::NOT_FOUND,
                "Order not found",
            ),

            AppError::InvalidStateTransition => (
                StatusCode::CONFLICT,
                "Invalid order state transition",
            ),

            AppError::DatabaseError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database error",
            ),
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

// ============================
// 4. POST - Create Order
// ============================

async fn create_order(
    State(state): State<AppState>,
    Json(payload): Json<CreateOrder>,
) -> Result<(StatusCode, Json<Order>), AppError> {

    if payload.symbol.trim().is_empty() {
        return Err(AppError::InvalidInput);
    }

    if payload.side != "buy" && payload.side != "sell" {
        return Err(AppError::InvalidInput);
    }

    if !payload.quantity.is_finite()
        || payload.quantity <= 0.0
    {
        return Err(AppError::InvalidInput);
    }

    let order = sqlx::query_as::<_, Order>(
        "INSERT INTO orders (symbol, side, quantity)
         VALUES ($1, $2, $3)
         RETURNING id, symbol, side,
         quantity::double precision AS quantity, status"
    )
    .bind(payload.symbol)
    .bind(payload.side)
    .bind(payload.quantity)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(order)))
}

// ============================
// 5. GET - Retrieve Order
// ============================

async fn get_order(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Order>, AppError> {

    let result = sqlx::query_as::<_, Order>(
        "SELECT id, symbol, side,
         quantity::double precision AS quantity, status
         FROM orders
         WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?;

    match result {
        Some(order) => Ok(Json(order)),
        None => Err(AppError::OrderNotFound),
    }
}

// ============================
// 6. PATCH - Update Order Status
// ============================

async fn update_order_status(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateOrderStatus>,
) -> Result<Json<Order>, AppError> {

    if payload.status != "filled"
        && payload.status != "cancelled"
    {
        return Err(AppError::InvalidInput);
    }

    let mut tx = state.pool.begin().await?;

    let current_status = sqlx::query_scalar::<_, String>(
        "SELECT status FROM orders
         WHERE id = $1
         FOR UPDATE"
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::OrderNotFound)?;

    if current_status != "pending" {
        tx.rollback().await?;

        return Err(AppError::InvalidStateTransition);
    }

    let order = sqlx::query_as::<_, Order>(
        "UPDATE orders
         SET status = $1
         WHERE id = $2
         RETURNING id, symbol, side,
         quantity::double precision AS quantity, status"
    )
    .bind(payload.status)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(order))
}

// ============================
// 7. Main Function
// ============================

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("PostgreSQL connected successfully");

    let state = AppState { pool };

    let app = Router::new()
        .route("/orders", post(create_order))
        .route("/orders/{id}", get(get_order))
        .route("/orders/{id}/status", patch(update_order_status))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:3000"
    )
    .await?;

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
