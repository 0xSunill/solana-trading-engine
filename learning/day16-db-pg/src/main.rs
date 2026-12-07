use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
 
 use serde::{Deserialize, Serialize};


#[derive(Serialize, FromRow)]
struct Order {
    id: i64,
    symbol: String,
    side: String,
    quantity: f64,
    status: String,
}

struct AppState {
    pool: sqlx::PgPool,
}

async fn get_order(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Order>, StatusCode> {

    let result = sqlx::query_as::<_, Order>(
        "SELECT id, symbol, side,
         quantity::double precision, status
         FROM orders WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| {
        eprintln!("Database error: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    match result {
        Some(order) => Ok(Json(order)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

#[derive(Deserialize)]
struct UpdateOrderStatus {
    status: String,
}


async fn update_order_status(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateOrderStatus>,
) -> Result<Json<Order>, StatusCode> {

    // 1. Validate status
   if payload.status != "pending"
    && payload.status != "filled"
    && payload.status != "cancelled"
{
    return Err(StatusCode::BAD_REQUEST);
}



    let result = sqlx::query_as::<_, Order>(
        "SELECT id, symbol, side,
         quantity::double precision, status
         FROM orders WHERE id = $1"
    )
    // 2. Write the UPDATE query using query_as()

    // 3. Bind the parameters

    // 4. Execute using fetch_optional()

    // 5. Handle database errors

    // 6. Handle Some(order) and None
}