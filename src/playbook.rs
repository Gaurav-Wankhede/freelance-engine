use crate::db::SkillRecord;
use crate::models::Lead;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutreachArtifacts {
    pub client_name: String,
    pub title: String,
    pub demands_analysis: String,
    pub matched_project_name: String,
    pub matched_project_url: String,
    pub cold_email_subject: String,
    pub cold_email_body: String,
    pub direct_message_linkedin: String,
    pub technical_proposal_plan: String,
}

pub struct PlaybookEngine;

impl PlaybookEngine {
    /// Synthesizes high-converting outreach artifacts grounded strictly in the client's
    /// extracted technical demands and your specific matching GitHub proof project.
    pub fn synthesize(lead: &Lead, matched_skill: Option<&SkillRecord>) -> OutreachArtifacts {
        let proof_url = if !lead.matched_project_url.is_empty() {
            lead.matched_project_url.clone()
        } else if let Some(sk) = matched_skill {
            sk.proof_url.clone()
        } else {
            "https://github.com/Gaurav-Wankhede/audio-engineering".to_string()
        };

        let proof_title = if !lead.matched_project_name.is_empty() {
            lead.matched_project_name.clone()
        } else if let Some(sk) = matched_skill {
            sk.name.clone()
        } else {
            "Rust & Distributed Systems Architecture".to_string()
        };

        let stack_str = lead.required_stack.join(", ");
        let demands_str = if !lead.demands_summary.is_empty() {
            lead.demands_summary.clone()
        } else {
            "Client demands high-performance, modular systems architecture with fail-closed safety.".to_string()
        };

        // 1. Cold Email (StoryBrand SB7 + SPIN Selling: Problem -> Proof -> 3-Step Plan)
        let cold_email_subject = format!("Architecture & roadmap for {}'s {}", lead.client_name, lead.title);
        let cold_email_body = format!(
            "Hi {} Team,\n\n\
            I analyzed your posting for {} -- your focus on solving {} is spot-on.\n\n\
            Most teams building with {} face the same core friction: architectural latency bottlenecks, complex state coordination bugs, or unmanageable technical debt that slows down releases.\n\n\
            I specialize strictly in building high-performance systems with sub-50ms response times, strict memory safety, and clean modular APIs.\n\n\
            Rather than generic claims, here is the exact verified proof of work:\n\
            - Verified Proof: {} ({})\n\n\
            Here is a concrete 3-step delivery roadmap we can execute without onboarding delay:\n\
            1. Diagnostic & Schema Audit: Map critical path bottlenecks and establish fail-closed types (free 15-minute diagnostic).\n\
            2. High-Performance Core Delivery: Ship production modules in {} with 100% automated test coverage.\n\
            3. Verification & Deployment: Benchmark throughput under load and deliver documented handover.\n\n\
            Are you open to a brief 10-minute async conversation this week to review the execution plan?\n\n\
            Best regards,\n\
            Gaurav Wankhede\n\
            Senior Systems & Creative Technologist\n\
            github.com/Gaurav-Wankhede",
            lead.client_name,
            lead.title,
            demands_str.to_lowercase(),
            stack_str,
            proof_url,
            proof_title,
            stack_str
        );

        // 2. Direct Message (<150 words for LinkedIn / X / HN)
        let direct_message_linkedin = format!(
            "Hi! Saw {} is looking for a {}.\n\n\
            I specialize in {} systems engineered for high throughput and sub-50ms execution. No agency layers or slow iterations -- just mathematically verified code.\n\n\
            Verified Proof Repository: {} ({})\n\n\
            Open to an async 10-minute chat or reviewing a 3-step technical roadmap for your team?",
            lead.client_name,
            lead.title,
            stack_str,
            proof_url,
            proof_title
        );

        // 3. Technical Proposal & Alex Hormozi $100M Value Guarantee
        let deliverables_formatted = if !lead.deliverables.is_empty() {
            lead.deliverables.iter().map(|d| format!("- {}", d)).collect::<Vec<_>>().join("\n")
        } else {
            "- Phase 1: Fail-closed architecture design & schema audit\n- Phase 2: Core high-performance module implementation\n- Phase 3: Automated verification suite & production deployment".to_string()
        };

        let technical_proposal_plan = format!(
            "### Technical Proposal & Execution Roadmap for {}: {}\n\n\
            Target Demands & Friction Solved:\n\
            {}\n\n\
            Deliverables & Milestone Scope:\n\
            {}\n\n\
            Verified Proof Anchor:\n\
            - {} ({})\n\n\
            Hormozi $100M Value Equation & Risk-Reversal Guarantee:\n\
            If the initial delivery milestone does not pass your latency, stability, and code quality review within the first 5 days, you pay $0. All code is delivered with 100% test coverage and strict CI verification.",
            lead.client_name,
            lead.title,
            demands_str,
            deliverables_formatted,
            proof_url,
            proof_title
        );

        OutreachArtifacts {
            client_name: lead.client_name.clone(),
            title: lead.title.clone(),
            demands_analysis: demands_str,
            matched_project_name: proof_title,
            matched_project_url: proof_url,
            cold_email_subject,
            cold_email_body,
            direct_message_linkedin,
            technical_proposal_plan,
        }
    }
}
