use axum::{
    Router,
    routing::{get, patch, post},
};

use crate::{
    handlers::{create_order, get_order, update_order_status},
    state::AppState,
};

pub fn create_routes(state: AppState) -> Router {
    Router::new()
        .route("/orders", post(create_order))
        .route("/orders/{id}", get(get_order))
        .route("/orders/{id}/status", patch(update_order_status))
        .with_state(state)
}
