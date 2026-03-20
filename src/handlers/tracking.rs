use actix_web::{web, HttpResponse};
use uuid::Uuid;

use crate::errors::ApiError;
use crate::models::milestone::AddMilestoneRequest;
use crate::services::tracking_service;
use crate::store::AppState;

pub async fn add_milestone(
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
    body: web::Json<AddMilestoneRequest>,
) -> Result<HttpResponse, ApiError> {
    let id = path.into_inner();
    let shipment = tracking_service::add_milestone(&state, id, body.into_inner())?;
    tracing::info!(shipment_id = %id, "Milestone added");
    Ok(HttpResponse::Ok().json(shipment))
}

pub async fn get_tracking_history(
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    let id = path.into_inner();
    let milestones = tracking_service::get_tracking_history(&state, id)?;
    Ok(HttpResponse::Ok().json(milestones))
}

pub async fn get_current_status(
    state: web::Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    let id = path.into_inner();
    let tracking = tracking_service::get_current_status(&state, id)?;
    Ok(HttpResponse::Ok().json(tracking))
}
