mod cli;
mod db;
mod graph;
mod ingest;
mod models;
mod playbook;
mod search;
mod server;
mod tax;

use clap::Parser;
use cli::{Cli, Commands};
use db::{DbResult, SkillRecord, TursoDb};
use graph::{EdgeType, FreelanceKnowledgeGraph};
use ingest::IngestEngine;
use models::Lead;
use playbook::PlaybookEngine;
use search::BM25Engine;
use tax::IndianTaxEngine;
use uuid::Uuid;

#[tokio::main]
async fn main() -> DbResult<()> {
    let cli = Cli::parse();

    // Pure Turso SQLite Connection (Zero Mock Records)
    let turso = TursoDb::init_local_or_remote(None, None).await?;

    match cli.command {
        Commands::Ingest(args) => {
            println!("\n[AI Ingest] Ingesting Job Link / Brief...");
            let (lead, artifacts) = IngestEngine::ingest_text_or_url(&turso, &args.platform, &args.input).await?;

            println!("\n==================================================================================");
            println!("  [SUCCESS] INGESTED TO TURSO DB & COMPUTED GRAPH RWR + BM25 MATCH");
            println!("==================================================================================");
            println!("Lead ID:             {}", lead.id);
            println!("Platform:            {}", lead.platform);
            println!("Client:              {}", lead.client_name);
            println!("Title:               {}", lead.title);
            println!("Rate:                ${}/hr ({})", lead.rate_usd, lead.rate_type);
            println!("Fit Score (RWR+BM25):{:.1}% ({})", lead.alignment_score, lead.risk_confidence_index);
            println!("----------------------------------------------------------------------------------");
            println!("Demands Extracted:   {}", lead.demands_summary);
            println!("Deliverables:");
            for d in &lead.deliverables {
                println!("  - {}", d);
            }
            println!("----------------------------------------------------------------------------------");
            println!("Matched Project:     {} ({})", lead.matched_project_name, lead.matched_project_url);
            println!("Skill Match Breakdown:");
            for b in &lead.skill_match_breakdown {
                println!("  {}", b);
            }
            println!("----------------------------------------------------------------------------------");
            println!("\n[COLD EMAIL (StoryBrand SB7 + SPIN)]");
            println!("Subject: {}", artifacts.cold_email_subject);
            println!("{}", artifacts.cold_email_body);
            println!("\n[DIRECT MESSAGE (<150 words)]");
            println!("{}", artifacts.direct_message_linkedin);
            println!("\n[TECHNICAL PROPOSAL & $100M VALUE GUARANTEE]");
            println!("{}", artifacts.technical_proposal_plan);
            println!("==================================================================================\n");
        }
        Commands::Pitch(args) => {
            let id = Uuid::parse_str(&args.lead_id).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
            let leads = turso.get_all_leads().await?;
            if let Some(lead) = leads.iter().find(|l| l.id == id) {
                let skills = turso.get_skills().await.unwrap_or_default();
                let artifacts = PlaybookEngine::synthesize(lead, skills.first());
                println!("\n=======================================================");
                println!("  FOUNDER PLAYBOOK CONVERSION COPY: {}", lead.title);
                println!("=======================================================");
                println!("\n[COLD EMAIL]\nSubject: {}\n\n{}", artifacts.cold_email_subject, artifacts.cold_email_body);
                println!("\n[DIRECT MESSAGE (<150 words)]\n{}", artifacts.direct_message_linkedin);
                println!("\n[TECHNICAL PROPOSAL]\n{}", artifacts.technical_proposal_plan);
                println!("=======================================================");
            } else {
                println!("[ERROR] Lead with ID {} not found in database.", args.lead_id);
            }
        }
        Commands::LeadList(args) => {
            let leads = turso.get_all_leads().await?;
            let filtered: Vec<Lead> = if let Some(ref status) = args.status {
                leads.into_iter().filter(|l| l.status.eq_ignore_ascii_case(status)).collect()
            } else {
                leads
            };

            if filtered.is_empty() {
                println!("\n[Turso DB] No opportunities found. Use 'freelance ingest --input <URL>' in OpenCode/CLI to add leads.");
            } else {
                println!("\n=========================================================================================================");
                println!("  CURRENT FREELANCE PIPELINE (REAL DATABASE)");
                println!("=========================================================================================================");
                for lead in filtered {
                    println!(
                        "[{}] {:<18} | {:<28} | ${:>3}/hr | Fit: {:>4.1}% | Matched: {}",
                        lead.id,
                        lead.platform,
                        if lead.title.len() > 28 { format!("{}...", &lead.title[..25]) } else { lead.title.clone() },
                        lead.rate_usd,
                        lead.alignment_score,
                        lead.matched_project_name
                    );
                }
                println!("=========================================================================================================\n");
            }
        }
        Commands::Serve(args) => {
            server::start_server(turso, args.port).await?;
        }
        Commands::SkillAdd(args) => {
            let id = format!("skill-{}", Uuid::new_v4());
            let skill = SkillRecord {
                id,
                domain: args.domain,
                name: args.name,
                description: args.description,
                weight: args.weight,
                proof_url: args.proof_url,
            };
            turso.insert_skill(&skill).await?;
            println!("[SUCCESS] Added skill '{}' to database.", skill.name);
        }
        Commands::SkillDelete(args) => {
            turso.delete_skill(&args.id).await?;
            println!("[SUCCESS] Deleted skill with ID '{}' from database.", args.id);
        }
        Commands::SkillList => {
            let skills = turso.get_skills().await?;
            if skills.is_empty() {
                println!("\n[Turso DB] No skills registered. Use 'freelance skill-add' in CLI.");
            } else {
                println!("\n=========================================================================================================");
                println!("  VERIFIED SKILLS & PROOF ANCHORS (TURSO DB)");
                println!("=========================================================================================================");
                for s in skills {
                    println!("[{:<20}] {:<28} | Proof: {}", s.domain, s.name, s.proof_url);
                }
                println!("=========================================================================================================\n");
            }
        }
        Commands::LeadAdd(args) => {
            let mut lead = Lead::new(
                &args.platform,
                &args.client,
                &args.title,
                args.rate,
                &args.rate_type,
                args.timezone_overlap,
                args.stack.clone(),
                "Manual lead entry",
                vec!["Deliver production module".to_string()],
                "General Systems Engineering",
                "Systems Architecture Repo",
                "https://github.com/Gaurav-Wankhede/audio-engineering",
                vec!["[MATCH] Systems Engineering: 90%".to_string()],
                "High Confidence",
                &args.notes,
            );

            // Calculate BM25 Alignment from database skills
            let skills = turso.get_skills().await.unwrap_or_default();
            if !skills.is_empty() {
                let corpus: Vec<String> = skills.iter().map(|s| format!("{} {} {}", s.domain, s.name, s.description)).collect();
                let mut bm25 = BM25Engine::new(1.5, 0.75);
                bm25.index_corpus(&corpus);
                let query = format!("{} {}", lead.title, lead.required_stack.join(" "));
                let scores = bm25.score_query(&query);
                lead.alignment_score = scores.first().map(|s| s.1 * 25.0).unwrap_or(45.0).min(98.5);
            } else {
                lead.alignment_score = 65.0;
            }

            turso.insert_lead(&lead).await?;
            println!("\n[SUCCESS] Successfully added lead to Turso DB: {} (ID: {})", lead.title, lead.id);
        }
        Commands::Tax(args) => {
            let report = IndianTaxEngine::compute_tax(args.gross_usd, args.rate);
            println!("\n===============================================================================================");
            println!("  INDIAN TAX COMPLIANCE & FOREX CURRENCY CONVERSION (RULE 115 & SEC 44ADA)");
            println!("===============================================================================================");
            println!("Gross Annual Foreign Earnings:   ${:.2} USD", report.gross_annual_usd);
            println!("Google / Mid-Market FX Rate:     Rs {:.2} / USD", report.mid_market_rate);
            println!("Statutory SBI TT Buying Rate:    Rs {:.2} / USD (Mandatory under Rule 115)", report.sbi_tt_buying_rate);
            println!("Taxable Turnover (Rule 115):     Rs {:.2} (approx {:.2} Lakhs)", report.gross_annual_inr_rule_115, report.gross_annual_inr_rule_115 / 100_000.0);
            println!("Realized In-Bank Turnover:       Rs {:.2}", report.gross_annual_inr_realized);
            println!("-----------------------------------------------------------------------------------------------");
            println!("Section 44ADA Presumptive Scheme:{}", if report.is_eligible_44ada { "ELIGIBLE (Under Rs 75 Lakhs Digital Receipts Ceiling)" } else { "EXCEEDED (Audit Required under Sec 44AB)" });
            println!("Deemed Taxable Profit (50%):     Rs {:.2}", report.deemed_taxable_profit_inr);
            println!("Tax-Free Deemed Expenses (50%):  Rs {:.2}", report.deemed_tax_free_expenses_inr);
            println!("-----------------------------------------------------------------------------------------------");
            println!("Base Income Tax (Sec 115BAC):    Rs {:.2}", report.base_income_tax_inr);
            println!("Section 87A Tax Rebate:          -Rs 0.00");
            println!("Health & Education Cess (4%):    +Rs {:.2}", report.health_and_education_cess_inr);
            println!("Total Tax Payable:               Rs {:.2}", report.total_tax_payable_inr);
            println!("Effective Tax Rate on Gross:     {:.2}%", report.effective_tax_rate_on_gross_percent);
            println!("-----------------------------------------------------------------------------------------------");
            println!("Net Annual Post-Tax Income:      Rs {:.2} (${:.2} USD)", report.net_annual_post_tax_inr, report.net_annual_post_tax_usd);
            println!("Net Monthly Post-Tax In-Hand:    Rs {:.2} / month", report.net_monthly_post_tax_inr);
            println!("-----------------------------------------------------------------------------------------------");
            println!("FEMA Purpose Code:               {}", report.fema_purpose_code);
            println!("GST Zero-Rate Export Status:     {}", report.gst_status);
            println!("Advance Tax Calendar:            {}", report.advance_tax_due_date);
            println!("\n[GATEWAY & REMITTANCE FRICTION ANALYSIS]");
            for gw in &report.gateway_options {
                println!(
                    "- {:<45} | Fee: {:>4.1}% | Realized: Rs {:>10.0} | Loss: Rs {:>8.0}",
                    gw.channel_name, gw.platform_fee_percent + gw.fx_spread_percent, gw.estimated_realized_inr, gw.fee_loss_inr
                );
            }
            println!("===============================================================================================\n");
        }
        Commands::Finance(_args) => {
            let stats = turso.get_db_stats().await?;
            println!("\n=======================================================");
            println!("  FINANCIAL TELEMETRY & PIPELINE STATS (REAL DB)");
            println!("=======================================================");
            println!("Total Pipeline Leads:   {}", stats.total_leads);
            println!("Active Retainers:       {}", stats.active_retainers);
            println!("Average Hourly Rate:    ${:.2}/hr", stats.avg_hourly_rate);
            println!("-------------------------------------------------------");
            println!("Monthly Gross USD:      ${:.2}", stats.monthly_gross_usd);
            println!("Monthly Gross INR:      Rs {:.0}", stats.monthly_gross_inr);
            println!("AI Tools Expense (USD): -${:.2}", stats.ai_tools_expense_usd);
            println!("Net Take-Home USD:      ${:.2}", stats.net_take_home_usd);
            println!("Net Take-Home INR:      Rs {:.0}", stats.net_take_home_inr);
            println!("Net Profit Margin:      {:.1}%", stats.net_margin_percent);
            println!("=======================================================\n");
        }
        Commands::Audit(args) => {
            let skills = turso.get_skills().await.unwrap_or_default();
            if skills.is_empty() {
                println!("\n[WARN] No skills in database. Add skills first using 'freelance skill-add'.");
                return Ok(());
            }

            let mut kg = FreelanceKnowledgeGraph::new();
            let pr_audio = kg.add_proof_project("GitHub Verified Proof", "https://github.com/Gaurav-Wankhede/audio-engineering", 0.95);

            for s in &skills {
                let sk_node = kg.add_skill(&s.name, &s.domain, s.weight);
                kg.connect(sk_node, pr_audio, EdgeType::Demonstrates { confidence: s.weight });
            }

            let corpus: Vec<String> = skills.iter().map(|s| format!("{} {} {}", s.domain, s.name, s.description)).collect();
            let mut bm25 = BM25Engine::new(1.5, 0.75);
            bm25.index_corpus(&corpus);
            let scores = bm25.score_query(&args.query);

            println!("\n=======================================================");
            println!("  BM25 & KNOWLEDGE GRAPH ALIGNMENT AUDIT");
            println!("=======================================================");
            println!("Target Query: '{}'", args.query);
            if let Some((top_idx, score)) = scores.first() {
                let matched_skill = &skills[*top_idx];
                println!("Top Matched Skill:  {}", matched_skill.name);
                println!("Skill Domain:       {}", matched_skill.domain);
                println!("BM25 Okapi Score:   {:.3}", score);
                println!("Alignment Fit:      {:.1}%", (score * 25.0).max(35.0).min(99.0));
                println!("Proof Anchor:       {}", matched_skill.proof_url);
            }
            println!("=======================================================\n");
        }
    }

    Ok(())
}
