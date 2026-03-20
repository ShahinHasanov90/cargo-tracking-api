use dashmap::DashMap;
use uuid::Uuid;

use crate::models::shipment::Shipment;

/// Thread-safe application state backed by DashMap for concurrent access.
pub struct AppState {
    pub shipments: DashMap<Uuid, Shipment>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            shipments: DashMap::new(),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
