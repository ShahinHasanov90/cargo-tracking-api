use actix_web::{web, HttpResponse};
use uuid::Uuid;

use crate::errors::ApiError;
use crate::models::shipment::{CreateShipmentRequest, UpdateStatusRequest};
use crate::services::shipment_service;
use crate::store::AppState;

pub async fn create_shipment(
    state: web::Data<AppState>,
    body: web::Json<CreateShipmentRequest>,
) -> Result<HttpResponse, ApiError> {
    let shipment = shipment_service::create_shipment(&state, body.into_inner())?;
    tracing::info!(shipment_id = %shipment.id, "Shipment created");
    Ok(HttpResponse::Created().json(shipment))
}

pub async fn get_shipment(
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    let id = path.into_inner();
    let shipment = shipment_service::get_shipment(&state, id)?;
    Ok(HttpResponse::Ok().json(shipment))
}

pub async fn list_shipments(
    state: web::Data<AppState>,
) -> Result<HttpResponse, ApiError> {
    let shipments = shipment_service::list_shipments(&state);
    Ok(HttpResponse::Ok().json(shipments))
}

pub async fn update_status(
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
    body: web::Json<UpdateStatusRequest>,
) -> Result<HttpResponse, ApiError> {
    let id = path.into_inner();
    let shipment = shipment_service::update_status(&state, id, body.into_inner().status)?;
    tracing::info!(shipment_id = %id, status = %shipment.status, "Status updated");
    Ok(HttpResponse::Ok().json(shipment))
}
