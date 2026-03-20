use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::shipment::ShipmentStatus;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingUpdate {
    pub shipment_id: Uuid,
    pub current_location: Option<String>,
    pub eta: Option<DateTime<Utc>>,
    pub status: ShipmentStatus,
    pub last_updated: DateTime<Utc>,
}
