use actix_web::{web, HttpResponse};
use serde::Deserialize;

use crate::errors::ApiError;
use crate::models::shipment::Shipment;
use crate::store::AppState;

#[derive(Debug, Deserialize)]
pub struct SearchParams {
    pub origin: Option<String>,
    pub destination: Option<String>,
    pub carrier: Option<String>,
    pub status: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

pub async fn search_shipments(
    state: web::Data<AppState>,
    query: web::Query<SearchParams>,
) -> Result<HttpResponse, ApiError> {
    let params = query.into_inner();
    let all_shipments: Vec<Shipment> = state
        .shipments
        .iter()
        .map(|entry| entry.value().clone())
        .collect();

    let results: Vec<Shipment> = all_shipments
        .into_iter()
        .filter(|s| {
            if let Some(ref origin) = params.origin {
                if !s.origin.to_lowercase().contains(&origin.to_lowercase()) {
                    return false;
                }
            }
            if let Some(ref dest) = params.destination {
                if !s.destination.to_lowercase().contains(&dest.to_lowercase()) {
                    return false;
                }
            }
            if let Some(ref carrier) = params.carrier {
                if !s.carrier.to_lowercase().contains(&carrier.to_lowercase()) {
                    return false;
                }
            }
            if let Some(ref status) = params.status {
                if s.status.to_string() != *status {
                    return false;
                }
            }
            if let Some(ref date_from) = params.date_from {
                if let Ok(from) = chrono::NaiveDate::parse_from_str(date_from, "%Y-%m-%d") {
                    let from_dt = from
                        .and_hms_opt(0, 0, 0)
                        .unwrap()
                        .and_utc();
                    if s.created_at < from_dt {
                        return false;
                    }
                }
            }
            if let Some(ref date_to) = params.date_to {
                if let Ok(to) = chrono::NaiveDate::parse_from_str(date_to, "%Y-%m-%d") {
                    let to_dt = to
                        .and_hms_opt(23, 59, 59)
                        .unwrap()
                        .and_utc();
                    if s.created_at > to_dt {
                        return false;
                    }
                }
            }
            true
        })
        .collect();

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "count": results.len(),
        "results": results,
    })))
}
