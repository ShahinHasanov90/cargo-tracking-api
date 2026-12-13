use chrono::Utc;
use uuid::Uuid;

use crate::errors::ApiError;
use crate::models::shipment::{CreateShipmentRequest, Shipment, ShipmentStatus};
use crate::store::AppState;

/// Validates shipment input fields.
fn validate_request(req: &CreateShipmentRequest) -> Result<(), ApiError> {
    if req.origin.trim().is_empty() {
        return Err(ApiError::ValidationError("Origin must not be empty".into()));
    }
    if req.destination.trim().is_empty() {
        return Err(ApiError::ValidationError("Destination must not be empty".into()));
    }
    if req.carrier.trim().is_empty() {
        return Err(ApiError::ValidationError("Carrier must not be empty".into()));
    }
    if req.hs_code.trim().is_empty() {
        return Err(ApiError::ValidationError("HS code must not be empty".into()));
    }
    if req.weight_kg <= 0.0 {
        return Err(ApiError::ValidationError("Weight must be positive".into()));
    }
    Ok(())
}

/// Validates whether a status transition is allowed.
fn validate_status_transition(
    current: &ShipmentStatus,
    next: &ShipmentStatus,
) -> Result<(), ApiError> {
    let allowed = match current {
        ShipmentStatus::Created => vec![
            ShipmentStatus::InTransit,
            ShipmentStatus::Cancelled,
        ],
        ShipmentStatus::InTransit => vec![
            ShipmentStatus::ClearanceHold,
            ShipmentStatus::Cleared,
            ShipmentStatus::Delivered,
            ShipmentStatus::Cancelled,
        ],
        ShipmentStatus::ClearanceHold => vec![
            ShipmentStatus::Cleared,
            ShipmentStatus::Cancelled,
        ],
        ShipmentStatus::Cleared => vec![
            ShipmentStatus::InTransit,
            ShipmentStatus::Delivered,
        ],
        ShipmentStatus::Delivered => vec![],
        ShipmentStatus::Cancelled => vec![],
    };

    if allowed.contains(next) {
        Ok(())
    } else {
        Err(ApiError::ValidationError(format!(
            "Invalid status transition from '{}' to '{}'",
            current, next
        )))
    }
}

/// Calculates a rough ETA based on shipment milestones.
/// Returns an estimated arrival time if the shipment is in transit.
pub fn estimate_eta(shipment: &Shipment) -> Option<chrono::DateTime<Utc>> {
    if shipment.status == ShipmentStatus::Delivered
        || shipment.status == ShipmentStatus::Cancelled
    {
        return None;
    }

    // Simple heuristic: ETA is 7 days from last milestone or creation
    let last_event = shipment
        .milestones
        .last()
        .map(|m| m.timestamp)
        .unwrap_or(shipment.created_at);

    Some(last_event + chrono::Duration::days(7))
}

pub fn create_shipment(
    state: &AppState,
    req: CreateShipmentRequest,
) -> Result<Shipment, ApiError> {
    validate_request(&req)?;

    let now = Utc::now();
    let shipment = Shipment {
        id: Uuid::new_v4(),
        origin: req.origin,
        destination: req.destination,
        carrier: req.carrier,
        hs_code: req.hs_code,
        weight_kg: req.weight_kg,
        status: ShipmentStatus::Created,
        milestones: Vec::new(),
        created_at: now,
        updated_at: now,
    };

    state.shipments.insert(shipment.id, shipment.clone());
    Ok(shipment)
}

pub fn get_shipment(state: &AppState, id: Uuid) -> Result<Shipment, ApiError> {
    state
        .shipments
        .get(&id)
        .map(|entry| entry.value().clone())
        .ok_or(ApiError::NotFound(format!("Shipment {} not found", id)))
}

pub fn list_shipments(state: &AppState) -> Vec<Shipment> {
    state
        .shipments
        .iter()
        .map(|entry| entry.value().clone())
        .collect()
}

pub fn update_status(
    state: &AppState,
    id: Uuid,
    new_status: ShipmentStatus,
) -> Result<Shipment, ApiError> {
    let mut shipment = state
        .shipments
        .get_mut(&id)
        .ok_or_else(|| ApiError::NotFound(format!("Shipment {} not found", id)))?;

    validate_status_transition(&shipment.status, &new_status)?;

    shipment.status = new_status;
    shipment.updated_at = Utc::now();

    Ok(shipment.clone())
}
