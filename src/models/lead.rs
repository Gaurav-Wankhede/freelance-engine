use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lead {
    pub id: Uuid,
    pub platform: String,
    pub client_name: String,
    pub title: String,
    pub rate_usd: f64,
    pub rate_type: String, // "hourly" or "fixed"
    pub timezone_overlap_hrs: f64,
    pub required_stack: Vec<String>,
    pub alignment_score: f64,
    pub demands_summary: String,
    pub deliverables: Vec<String>,
    pub matched_skill_name: String,
    pub matched_project_name: String,
    pub matched_project_url: String,
    pub skill_match_breakdown: Vec<String>,
    pub risk_confidence_index: String,
    pub status: String, // "lead", "applied", "interviewing", "active", "completed"
    pub notes: String,
    pub created_at: DateTime<Utc>,
}

impl Lead {
    pub fn new(
        platform: &str,
        client_name: &str,
        title: &str,
        rate_usd: f64,
        rate_type: &str,
        timezone_overlap_hrs: f64,
        required_stack: Vec<String>,
        demands_summary: &str,
        deliverables: Vec<String>,
        matched_skill_name: &str,
        matched_project_name: &str,
        matched_project_url: &str,
        skill_match_breakdown: Vec<String>,
        risk_confidence_index: &str,
        notes: &str,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            platform: platform.to_string(),
            client_name: client_name.to_string(),
            title: title.to_string(),
            rate_usd,
            rate_type: rate_type.to_string(),
            timezone_overlap_hrs,
            required_stack,
            alignment_score: 0.0,
            demands_summary: demands_summary.to_string(),
            deliverables,
            matched_skill_name: matched_skill_name.to_string(),
            matched_project_name: matched_project_name.to_string(),
            matched_project_url: matched_project_url.to_string(),
            skill_match_breakdown,
            risk_confidence_index: risk_confidence_index.to_string(),
            status: "lead".to_string(),
            notes: notes.to_string(),
            created_at: Utc::now(),
        }
    }
}
