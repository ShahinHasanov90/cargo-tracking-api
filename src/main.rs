use actix_web::{web, App, HttpServer, middleware};
use tracing_actix_web::TracingLogger;

use cargo_tracking_api::handlers;
use cargo_tracking_api::store::AppState;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("cargo_tracking_api=debug,actix_web=info")
        .init();

    tracing::info!("Starting Cargo Tracking API on 127.0.0.1:8080");

    let state = web::Data::new(AppState::new());

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap(TracingLogger::default())
            .wrap(middleware::Compress::default())
            .route("/health", web::get().to(cargo_tracking_api::health_check))
            .service(
                web::scope("/api")
                    .service(
                        web::scope("/shipments")
                            .route("", web::post().to(handlers::shipments::create_shipment))
                            .route("", web::get().to(handlers::shipments::list_shipments))
                            .route("/{id}", web::get().to(handlers::shipments::get_shipment))
                            .route("/{id}/status", web::put().to(handlers::shipments::update_status))
                            .route("/{id}/milestones", web::post().to(handlers::tracking::add_milestone))
                            .route("/{id}/tracking", web::get().to(handlers::tracking::get_tracking_history))
                            .route("/{id}/tracking/current", web::get().to(handlers::tracking::get_current_status)),
                    )
                    .service(
                        web::scope("/search")
                            .route("/shipments", web::get().to(handlers::search::search_shipments)),
                    ),
            )
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
