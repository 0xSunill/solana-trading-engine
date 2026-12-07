use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Deserialize)]
pub struct CreateOrder {
    pub symbol: String,
    pub side: String,
    pub quantity: f64,
}

#[derive(Serialize, FromRow)]
pub struct Order {
    pub id: i64,
    pub symbol: String,
    pub side: String,
    pub quantity: f64,
    pub status: String,
}

#[derive(Deserialize)]
pub struct UpdateOrderStatus {
    pub status: String,
}
