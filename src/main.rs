//! Warehouse Query API - A RESTful API demonstrating the Builder Pattern.

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;

mod handlers;
mod models;
mod query_builder;
mod validators;
mod warehouse_client;

#[tokio::main]
async fn main() {
    println!("Starting Warehouse Query API...");
    println!();

    let app = Router::new()
        .route("/query/build", post(handlers::build_query))
        .route("/query/execute", post(handlers::execute_query))
        .route("/query/examples", get(handlers::get_examples))
        .route("/health", get(handlers::health_check))
        .layer(CorsLayer::permissive());

    let addr = "127.0.0.1:3000";
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    println!("Warehouse Query API running on http://{}", addr);
    println!();
    println!("API Endpoints:");
    println!("   POST   /query/build    - Build a warehouse query");
    println!("   POST   /query/execute  - Build and execute a query");
    println!("   GET    /query/examples - Get example queries");
    println!("   GET    /health         - Health check");
    println!();
    println!("Using Builder Pattern for flexible query construction!");
    println!();

    axum::serve(listener, app).await.unwrap();
}
