mod db;
mod error;
mod handlers;
mod models;
mod routes;
mod state;

use crate::{db::connect_db, routes::create_routes, state::AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let pool = connect_db().await?;

    let state = AppState { pool };

    let app = create_routes(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;

    println!("Server running on http://127.0.0.1:3000");

    axum::serve(listener, app).await?;

    Ok(())
}
