use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    Departed,
    Arrived,
    ClearanceHold,
    Cleared,
    Delivered,
}

impl std::fmt::Display for EventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventType::Departed => write!(f, "departed"),
            EventType::Arrived => write!(f, "arrived"),
            EventType::ClearanceHold => write!(f, "clearance_hold"),
            EventType::Cleared => write!(f, "cleared"),
            EventType::Delivered => write!(f, "delivered"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    pub timestamp: DateTime<Utc>,
    pub location: String,
    pub event_type: EventType,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddMilestoneRequest {
    pub location: String,
    pub event_type: EventType,
    pub notes: Option<String>,
}
