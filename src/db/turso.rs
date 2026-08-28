use crate::models::Lead;
use libsql::{Builder, Connection};
use uuid::Uuid;
use std::sync::Arc;
use serde::{Deserialize, Serialize};

pub type DbResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Clone)]
pub struct TursoDb {
    pub conn: Arc<Connection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillRecord {
    pub id: String,
    pub domain: String,
    pub name: String,
    pub description: String,
    pub weight: f64,
    pub proof_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbStats {
    pub total_leads: usize,
    pub active_retainers: usize,
    pub monthly_gross_usd: f64,
    pub monthly_gross_inr: f64,
    pub ai_tools_expense_usd: f64,
    pub net_take_home_usd: f64,
    pub net_take_home_inr: f64,
    pub net_margin_percent: f64,
    pub avg_hourly_rate: f64,
}

impl TursoDb {
    pub async fn init_local_or_remote(db_url: Option<&str>, auth_token: Option<&str>) -> DbResult<Self> {
        let db = if let (Some(url), Some(token)) = (db_url, auth_token) {
            println!("[Database] Connecting to Turso Cloud DB at: {}", url);
            Builder::new_remote(url.to_string(), token.to_string()).build().await?
        } else {
            let local_db_path = "freelance_local.db";
            Builder::new_local(local_db_path).build().await?
        };

        let conn = db.connect()?;

        // 1. Leads Table (with Precise Demands & Project Matching columns)
        conn.execute(
            "CREATE TABLE IF NOT EXISTS leads (
                id TEXT PRIMARY KEY,
                platform TEXT NOT NULL,
                client_name TEXT NOT NULL,
                title TEXT NOT NULL,
                rate_usd REAL NOT NULL,
                rate_type TEXT NOT NULL,
                timezone_overlap_hrs REAL NOT NULL,
                required_stack TEXT NOT NULL,
                alignment_score REAL NOT NULL,
                demands_summary TEXT NOT NULL DEFAULT '',
                deliverables TEXT NOT NULL DEFAULT '[]',
                matched_skill_name TEXT NOT NULL DEFAULT '',
                matched_project_name TEXT NOT NULL DEFAULT '',
                matched_project_url TEXT NOT NULL DEFAULT '',
                skill_match_breakdown TEXT NOT NULL DEFAULT '[]',
                risk_confidence_index TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL,
                notes TEXT,
                created_at TEXT NOT NULL
            );",
            (),
        ).await?;

        // 2. Skills Table (User-managed verified skills)
        conn.execute(
            "CREATE TABLE IF NOT EXISTS skills (
                id TEXT PRIMARY KEY,
                domain TEXT NOT NULL,
                name TEXT NOT NULL,
                description TEXT NOT NULL,
                weight REAL NOT NULL,
                proof_url TEXT NOT NULL
            );",
            (),
        ).await?;

        Ok(Self {
            conn: Arc::new(conn),
        })
    }

    pub async fn insert_skill(&self, skill: &SkillRecord) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO skills (id, domain, name, description, weight, proof_url) VALUES (?1, ?2, ?3, ?4, ?5, ?6);",
            libsql::params![
                skill.id.clone(),
                skill.domain.clone(),
                skill.name.clone(),
                skill.description.clone(),
                skill.weight,
                skill.proof_url.clone()
            ],
        ).await?;
        Ok(())
    }

    pub async fn delete_skill(&self, id: &str) -> DbResult<()> {
        self.conn.execute(
            "DELETE FROM skills WHERE id = ?1;",
            libsql::params![id.to_string()],
        ).await?;
        Ok(())
    }

    pub async fn get_skills(&self) -> DbResult<Vec<SkillRecord>> {
        let mut rows = self.conn.query("SELECT id, domain, name, description, weight, proof_url FROM skills;", ()).await?;
        let mut skills = Vec::new();

        while let Some(row) = rows.next().await? {
            skills.push(SkillRecord {
                id: row.get(0)?,
                domain: row.get(1)?,
                name: row.get(2)?,
                description: row.get(3)?,
                weight: row.get(4)?,
                proof_url: row.get(5)?,
            });
        }
        Ok(skills)
    }

    pub async fn insert_lead(&self, lead: &Lead) -> DbResult<()> {
        let stack_str = serde_json::to_string(&lead.required_stack)?;
        let deliverables_str = serde_json::to_string(&lead.deliverables)?;
        let breakdown_str = serde_json::to_string(&lead.skill_match_breakdown)?;

        self.conn.execute(
            "INSERT INTO leads (
                id, platform, client_name, title, rate_usd, rate_type, timezone_overlap_hrs,
                required_stack, alignment_score, demands_summary, deliverables, matched_skill_name,
                matched_project_name, matched_project_url, skill_match_breakdown, risk_confidence_index,
                status, notes, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19);",
            libsql::params![
                lead.id.to_string(),
                lead.platform.clone(),
                lead.client_name.clone(),
                lead.title.clone(),
                lead.rate_usd,
                lead.rate_type.clone(),
                lead.timezone_overlap_hrs,
                stack_str,
                lead.alignment_score,
                lead.demands_summary.clone(),
                deliverables_str,
                lead.matched_skill_name.clone(),
                lead.matched_project_name.clone(),
                lead.matched_project_url.clone(),
                breakdown_str,
                lead.risk_confidence_index.clone(),
                lead.status.clone(),
                lead.notes.clone(),
                lead.created_at.to_rfc3339()
            ],
        ).await?;
        Ok(())
    }

    pub async fn update_lead_status(&self, id: &Uuid, new_status: &str) -> DbResult<()> {
        self.conn.execute(
            "UPDATE leads SET status = ?1 WHERE id = ?2;",
            libsql::params![new_status.to_string(), id.to_string()],
        ).await?;
        Ok(())
    }

    pub async fn delete_lead(&self, id: &Uuid) -> DbResult<()> {
        self.conn.execute(
            "DELETE FROM leads WHERE id = ?1;",
            libsql::params![id.to_string()],
        ).await?;
        Ok(())
    }

    pub async fn get_all_leads(&self) -> DbResult<Vec<Lead>> {
        let mut rows = self.conn.query(
            "SELECT id, platform, client_name, title, rate_usd, rate_type, timezone_overlap_hrs,
                    required_stack, alignment_score, demands_summary, deliverables, matched_skill_name,
                    matched_project_name, matched_project_url, skill_match_breakdown, risk_confidence_index,
                    status, notes, created_at
             FROM leads ORDER BY created_at DESC;",
            (),
        ).await?;
        let mut leads = Vec::new();

        while let Some(row) = rows.next().await? {
            let id_str: String = row.get(0)?;
            let platform: String = row.get(1)?;
            let client_name: String = row.get(2)?;
            let title: String = row.get(3)?;
            let rate_usd: f64 = row.get(4)?;
            let rate_type: String = row.get(5)?;
            let timezone_overlap_hrs: f64 = row.get(6)?;
            let stack_str: String = row.get(7)?;
            let alignment_score: f64 = row.get(8)?;
            let demands_summary: String = row.get(9).unwrap_or_default();
            let deliverables_str: String = row.get(10).unwrap_or_else(|_| "[]".to_string());
            let matched_skill_name: String = row.get(11).unwrap_or_default();
            let matched_project_name: String = row.get(12).unwrap_or_default();
            let matched_project_url: String = row.get(13).unwrap_or_default();
            let breakdown_str: String = row.get(14).unwrap_or_else(|_| "[]".to_string());
            let risk_confidence_index: String = row.get(15).unwrap_or_default();
            let status: String = row.get(16)?;
            let notes: String = row.get(17).unwrap_or_default();
            let created_at_str: String = row.get(18)?;

            let stack: Vec<String> = serde_json::from_str(&stack_str).unwrap_or_default();
            let deliverables: Vec<String> = serde_json::from_str(&deliverables_str).unwrap_or_default();
            let skill_match_breakdown: Vec<String> = serde_json::from_str(&breakdown_str).unwrap_or_default();

            let id = Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::new_v4());
            let created_at = chrono::DateTime::parse_from_rfc3339(&created_at_str)
                .map(|dt| dt.with_timezone(&chrono::Utc))
                .unwrap_or_else(|_| chrono::Utc::now());

            leads.push(Lead {
                id,
                platform,
                client_name,
                title,
                rate_usd,
                rate_type,
                timezone_overlap_hrs,
                required_stack: stack,
                alignment_score,
                demands_summary,
                deliverables,
                matched_skill_name,
                matched_project_name,
                matched_project_url,
                skill_match_breakdown,
                risk_confidence_index,
                status,
                notes,
                created_at,
            });
        }

        Ok(leads)
    }

    pub async fn get_db_stats(&self) -> DbResult<DbStats> {
        let leads = self.get_all_leads().await?;
        let total_leads = leads.len();
        let active_retainers = leads.iter().filter(|l| l.status == "active").count();

        let mut monthly_gross_usd = 0.0;
        let mut total_rate = 0.0;

        for l in &leads {
            total_rate += l.rate_usd;
            if l.status == "active" {
                if l.rate_type == "hourly" {
                    monthly_gross_usd += l.rate_usd * 40.0 * 4.0; // 160 hours / month
                } else {
                    monthly_gross_usd += l.rate_usd; // Fixed-price milestone
                }
            }
        }

        let avg_hourly_rate = if total_leads > 0 { total_rate / total_leads as f64 } else { 0.0 };
        let usd_inr_rate = 86.5;
        let monthly_gross_inr = monthly_gross_usd * usd_inr_rate;
        let ai_tools_expense_usd = if monthly_gross_usd > 0.0 { 250.0 } else { 0.0 };
        let net_take_home_usd = (monthly_gross_usd - ai_tools_expense_usd).max(0.0);
        let net_take_home_inr = net_take_home_usd * usd_inr_rate;
        let net_margin_percent = if monthly_gross_usd > 0.0 { (net_take_home_usd / monthly_gross_usd) * 100.0 } else { 0.0 };

        Ok(DbStats {
            total_leads,
            active_retainers,
            monthly_gross_usd,
            monthly_gross_inr,
            ai_tools_expense_usd,
            net_take_home_usd,
            net_take_home_inr,
            net_margin_percent,
            avg_hourly_rate,
        })
    }
}
