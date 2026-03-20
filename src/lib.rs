pub mod errors;
pub mod handlers;
pub mod models;
pub mod services;
pub mod store;

use actix_web::HttpResponse;

pub async fn health_check() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "cargo-tracking-api",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}
