use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::milestone::Milestone;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShipmentStatus {
    Created,
    InTransit,
    ClearanceHold,
    Cleared,
    Delivered,
    Cancelled,
}

impl std::fmt::Display for ShipmentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShipmentStatus::Created => write!(f, "created"),
            ShipmentStatus::InTransit => write!(f, "in_transit"),
            ShipmentStatus::ClearanceHold => write!(f, "clearance_hold"),
            ShipmentStatus::Cleared => write!(f, "cleared"),
            ShipmentStatus::Delivered => write!(f, "delivered"),
            ShipmentStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shipment {
    pub id: Uuid,
    pub origin: String,
    pub destination: String,
    pub carrier: String,
    pub hs_code: String,
    pub weight_kg: f64,
    pub status: ShipmentStatus,
    pub milestones: Vec<Milestone>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateShipmentRequest {
    pub origin: String,
    pub destination: String,
    pub carrier: String,
    pub hs_code: String,
    pub weight_kg: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStatusRequest {
    pub status: ShipmentStatus,
}
