
use axum::{
    Json, Router, routing::{get, post},
};
use serde::Serialize;

#[derive(Serialize)]
struct PriceResponse {
    symbol: String,
    price: f64,
}

async fn health() -> &'static str {
    "Trading backend is running!"
}

async fn price() -> Json<PriceResponse> {
    Json(PriceResponse {
        symbol: "SOL".to_string(),
        price: 200.0,
    })
}

async fn create_order(Json(order): Json<serde_json::Value>) -> Json<serde_json::Value> {
    // In a real application, you would process the order here.
    // For this example, we just echo back the received order.
    Json(order)
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/orders", post(create_order))
        .route("/price", get(price));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind TCP listener");

    println!("Server running at http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("Server failed");
}
