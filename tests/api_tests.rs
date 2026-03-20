use actix_web::{test, web, App};
use serde_json::{json, Value};

use cargo_tracking_api::handlers;
use cargo_tracking_api::store::AppState;

async fn setup_app(
) -> impl actix_web::dev::Service<actix_http::Request, Response = actix_web::dev::ServiceResponse, Error = actix_web::Error>
{
    let state = web::Data::new(AppState::new());
    test::init_service(
        App::new()
            .app_data(state.clone())
            .route("/health", web::get().to(cargo_tracking_api::health_check))
            .service(
                web::scope("/api")
                    .service(
                        web::scope("/shipments")
                            .route("", web::post().to(handlers::shipments::create_shipment))
                            .route("", web::get().to(handlers::shipments::list_shipments))
                            .route("/{id}", web::get().to(handlers::shipments::get_shipment))
                            .route(
                                "/{id}/status",
                                web::put().to(handlers::shipments::update_status),
                            )
                            .route(
                                "/{id}/milestones",
                                web::post().to(handlers::tracking::add_milestone),
                            )
                            .route(
                                "/{id}/tracking",
                                web::get().to(handlers::tracking::get_tracking_history),
                            )
                            .route(
                                "/{id}/tracking/current",
                                web::get().to(handlers::tracking::get_current_status),
                            ),
                    )
                    .service(
                        web::scope("/search")
                            .route(
                                "/shipments",
                                web::get().to(handlers::search::search_shipments),
                            ),
                    ),
            ),
    )
    .await
}

async fn post_shipment(
    app: &impl actix_web::dev::Service<
        actix_http::Request,
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
    >,
) -> Value {
    let payload = json!({
        "origin": "Shanghai, CN",
        "destination": "Rotterdam, NL",
        "carrier": "Maersk",
        "hs_code": "8471.30",
        "weight_kg": 15000.0
    });

    let req = test::TestRequest::post()
        .uri("/api/shipments")
        .set_json(&payload)
        .to_request();

    let resp = test::call_service(app, req).await;
    assert_eq!(resp.status(), 201);
    test::read_body_json(resp).await
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_health_check() {
    let app = setup_app().await;

    let req = test::TestRequest::get().uri("/health").to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["status"], "healthy");
    assert_eq!(body["service"], "cargo-tracking-api");
}

#[actix_web::test]
async fn test_create_shipment() {
    let app = setup_app().await;
    let body = post_shipment(&app).await;

    assert_eq!(body["origin"], "Shanghai, CN");
    assert_eq!(body["destination"], "Rotterdam, NL");
    assert_eq!(body["carrier"], "Maersk");
    assert_eq!(body["status"], "created");
    assert!(body["id"].is_string());
}

#[actix_web::test]
async fn test_create_shipment_validation_error() {
    let app = setup_app().await;

    let payload = json!({
        "origin": "",
        "destination": "Rotterdam, NL",
        "carrier": "Maersk",
        "hs_code": "8471.30",
        "weight_kg": 15000.0
    });

    let req = test::TestRequest::post()
        .uri("/api/shipments")
        .set_json(&payload)
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 400);
}

#[actix_web::test]
async fn test_get_shipment() {
    let app = setup_app().await;
    let created = post_shipment(&app).await;
    let id = created["id"].as_str().unwrap();

    let req = test::TestRequest::get()
        .uri(&format!("/api/shipments/{}", id))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["id"], id);
}

#[actix_web::test]
async fn test_get_shipment_not_found() {
    let app = setup_app().await;

    let req = test::TestRequest::get()
        .uri("/api/shipments/00000000-0000-0000-0000-000000000000")
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 404);
}

#[actix_web::test]
async fn test_list_shipments() {
    let app = setup_app().await;

    post_shipment(&app).await;
    post_shipment(&app).await;

    let req = test::TestRequest::get()
        .uri("/api/shipments")
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let body: Value = test::read_body_json(resp).await;
    assert!(body.as_array().unwrap().len() >= 2);
}

#[actix_web::test]
async fn test_update_shipment_status() {
    let app = setup_app().await;
    let created = post_shipment(&app).await;
    let id = created["id"].as_str().unwrap();

    let payload = json!({ "status": "in_transit" });
    let req = test::TestRequest::put()
        .uri(&format!("/api/shipments/{}/status", id))
        .set_json(&payload)
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["status"], "in_transit");
}

#[actix_web::test]
async fn test_add_milestone_and_get_tracking() {
    let app = setup_app().await;
    let created = post_shipment(&app).await;
    let id = created["id"].as_str().unwrap();

    // Add a milestone
    let milestone = json!({
        "location": "Shanghai Port",
        "event_type": "departed",
        "notes": "Container loaded onto vessel"
    });

    let req = test::TestRequest::post()
        .uri(&format!("/api/shipments/{}/milestones", id))
        .set_json(&milestone)
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    // Get tracking history
    let req = test::TestRequest::get()
        .uri(&format!("/api/shipments/{}/tracking", id))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let body: Value = test::read_body_json(resp).await;
    let milestones = body.as_array().unwrap();
    assert_eq!(milestones.len(), 1);
    assert_eq!(milestones[0]["location"], "Shanghai Port");
    assert_eq!(milestones[0]["event_type"], "departed");
}

#[actix_web::test]
async fn test_get_current_tracking_status() {
    let app = setup_app().await;
    let created = post_shipment(&app).await;
    let id = created["id"].as_str().unwrap();

    // Add a milestone first
    let milestone = json!({
        "location": "Singapore Hub",
        "event_type": "arrived"
    });

    let req = test::TestRequest::post()
        .uri(&format!("/api/shipments/{}/milestones", id))
        .set_json(&milestone)
        .to_request();
    test::call_service(&app, req).await;

    // Get current status
    let req = test::TestRequest::get()
        .uri(&format!("/api/shipments/{}/tracking/current", id))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["current_location"], "Singapore Hub");
    assert_eq!(body["status"], "created");
    assert!(body["eta"].is_string());
}

#[actix_web::test]
async fn test_search_shipments_by_origin() {
    let app = setup_app().await;
    post_shipment(&app).await;

    let req = test::TestRequest::get()
        .uri("/api/search/shipments?origin=Shanghai")
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let body: Value = test::read_body_json(resp).await;
    assert!(body["count"].as_u64().unwrap() >= 1);
}

#[actix_web::test]
async fn test_search_shipments_by_carrier() {
    let app = setup_app().await;
    post_shipment(&app).await;

    let req = test::TestRequest::get()
        .uri("/api/search/shipments?carrier=Maersk")
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let body: Value = test::read_body_json(resp).await;
    assert!(body["count"].as_u64().unwrap() >= 1);

    // Search for non-existent carrier
    let req = test::TestRequest::get()
        .uri("/api/search/shipments?carrier=NonExistent")
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);

    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["count"].as_u64().unwrap(), 0);
}

#[actix_web::test]
async fn test_invalid_status_transition() {
    let app = setup_app().await;
    let created = post_shipment(&app).await;
    let id = created["id"].as_str().unwrap();

    // Try to transition directly from "created" to "delivered" (invalid)
    let payload = json!({ "status": "delivered" });
    let req = test::TestRequest::put()
        .uri(&format!("/api/shipments/{}/status", id))
        .set_json(&payload)
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 400);
}
