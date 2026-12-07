use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    error::AppError,
    models::{CreateOrder, Order, UpdateOrderStatus},
    state::AppState,
};

// ============================
// POST - Create Order
// ============================

pub async fn create_order(
    State(state): State<AppState>,
    Json(payload): Json<CreateOrder>,
) -> Result<(StatusCode, Json<Order>), AppError> {
    if payload.symbol.trim().is_empty() {
        return Err(AppError::InvalidInput);
    }

    if payload.side != "buy" && payload.side != "sell" {
        return Err(AppError::InvalidInput);
    }

    if !payload.quantity.is_finite() || payload.quantity <= 0.0 {
        return Err(AppError::InvalidInput);
    }

    let order = sqlx::query_as::<_, Order>(
        "INSERT INTO orders (symbol, side, quantity)
         VALUES ($1, $2, $3)
         RETURNING id, symbol, side,
         quantity::double precision AS quantity, status",
    )
    .bind(payload.symbol)
    .bind(payload.side)
    .bind(payload.quantity)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(order)))
}

// ============================
// GET - Retrieve Order
// ============================

pub async fn get_order(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Order>, AppError> {
    let result = sqlx::query_as::<_, Order>(
        "SELECT id, symbol, side,
         quantity::double precision AS quantity, status
         FROM orders
         WHERE id = $1",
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
// PATCH - Update Order Status
// ============================

pub async fn update_order_status(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateOrderStatus>,
) -> Result<Json<Order>, AppError> {
    if payload.status != "filled" && payload.status != "cancelled" {
        return Err(AppError::InvalidInput);
    }

    let mut tx = state.pool.begin().await?;

    let current_status = sqlx::query_scalar::<_, String>(
        "SELECT status FROM orders
         WHERE id = $1
         FOR UPDATE",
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
         quantity::double precision AS quantity, status",
    )
    .bind(payload.status)
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(order))
}
