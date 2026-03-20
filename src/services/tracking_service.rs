use chrono::Utc;
use uuid::Uuid;

use crate::errors::ApiError;
use crate::models::milestone::{AddMilestoneRequest, Milestone};
use crate::models::shipment::Shipment;
use crate::models::tracking::TrackingUpdate;
use crate::services::shipment_service;
use crate::store::AppState;

/// Adds a milestone to the specified shipment.
pub fn add_milestone(
    state: &AppState,
    shipment_id: Uuid,
    req: AddMilestoneRequest,
) -> Result<Shipment, ApiError> {
    let mut shipment = state
        .shipments
        .get_mut(&shipment_id)
        .ok_or_else(|| ApiError::NotFound(format!("Shipment {} not found", shipment_id)))?;

    let milestone = Milestone {
        timestamp: Utc::now(),
        location: req.location,
        event_type: req.event_type,
        notes: req.notes,
    };

    shipment.milestones.push(milestone);
    shipment.updated_at = Utc::now();

    // Sort milestones by timestamp to maintain chronological order
    shipment.milestones.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

    Ok(shipment.clone())
}

/// Returns the full milestone history for a shipment, sorted chronologically.
pub fn get_tracking_history(
    state: &AppState,
    shipment_id: Uuid,
) -> Result<Vec<Milestone>, ApiError> {
    let shipment = state
        .shipments
        .get(&shipment_id)
        .ok_or_else(|| ApiError::NotFound(format!("Shipment {} not found", shipment_id)))?;

    let mut milestones = shipment.milestones.clone();
    milestones.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    Ok(milestones)
}

/// Returns the current tracking status, including location and ETA.
pub fn get_current_status(
    state: &AppState,
    shipment_id: Uuid,
) -> Result<TrackingUpdate, ApiError> {
    let shipment = state
        .shipments
        .get(&shipment_id)
        .ok_or_else(|| ApiError::NotFound(format!("Shipment {} not found", shipment_id)))?;

    let current_location = shipment.milestones.last().map(|m| m.location.clone());
    let eta = shipment_service::estimate_eta(&shipment);

    Ok(TrackingUpdate {
        shipment_id: shipment.id,
        current_location,
        eta,
        status: shipment.status.clone(),
        last_updated: shipment.updated_at,
    })
}

/// Calculates the total transit duration from first to last milestone.
pub fn calculate_transit_duration(
    milestones: &[Milestone],
) -> Option<chrono::Duration> {
    if milestones.len() < 2 {
        return None;
    }
    let first = milestones.first()?.timestamp;
    let last = milestones.last()?.timestamp;
    Some(last - first)
}
