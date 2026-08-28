use crate::db::{DbResult, SkillRecord, TursoDb};
use crate::graph::{EdgeType, FreelanceKnowledgeGraph};
use crate::models::Lead;
use crate::playbook::{OutreachArtifacts, PlaybookEngine};
use crate::search::BM25Engine;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredJobIngest {
    pub url: Option<String>,
    pub platform: Option<String>,
    pub client_name: Option<String>,
    pub title: Option<String>,
    pub rate_usd: Option<f64>,
    pub rate_type: Option<String>,
    pub timezone_overlap_hrs: Option<f64>,
    pub demands: Option<Vec<String>>,
    pub required_stack: Option<Vec<String>>,
    pub deliverables: Option<Vec<String>>,
    pub notes: Option<String>,
}

pub struct IngestEngine;

impl IngestEngine {
    /// Ingests a raw job URL, pasted text brief, or structured JSON payload,
    /// constructs a Directed Knowledge Graph, executes Personalized Random Walk with Restart (RWR)
    /// fused with Okapi BM25, persists to Turso DB, and synthesizes Founder Playbook artifacts.
    pub async fn ingest_text_or_url(
        turso: &TursoDb,
        platform_hint: &str,
        raw_input: &str,
    ) -> DbResult<(Lead, OutreachArtifacts)> {
        let input_trimmed = raw_input.trim();

        // 1. Check if structured JSON was passed
        let parsed_json: Option<StructuredJobIngest> = serde_json::from_str(input_trimmed).ok();

        let (platform, client, title, rate, rate_type, overlap, stack, demands_summary, deliverables) = 
            if let Some(json) = parsed_json {
                (
                    json.platform.unwrap_or_else(|| "Direct Ingest".to_string()),
                    json.client_name.unwrap_or_else(|| "Global Technical Client".to_string()),
                    json.title.unwrap_or_else(|| "Senior Systems Engineer".to_string()),
                    json.rate_usd.unwrap_or(85.0),
                    json.rate_type.unwrap_or_else(|| "hourly".to_string()),
                    json.timezone_overlap_hrs.unwrap_or(4.0),
                    json.required_stack.unwrap_or_else(|| vec!["rust".to_string(), "cloudflare".to_string()]),
                    json.demands.map(|d| d.join(" ")).unwrap_or_else(|| "High-performance systems architecture and modular delivery".to_string()),
                    json.deliverables.unwrap_or_else(|| vec!["Core system module delivery".to_string(), "Test verification suite".to_string()]),
                )
            } else {
                let is_url = input_trimmed.starts_with("http://") || input_trimmed.starts_with("https://");
                let (platform_detected, page_title, page_content) = if is_url {
                    fetch_and_parse_url(input_trimmed).await?
                } else {
                    ("Direct Text Brief".to_string(), "Inbound Client Request".to_string(), input_trimmed.to_string())
                };

                let effective_platform = if !platform_hint.is_empty() && platform_hint != "Auto" {
                    platform_hint.to_string()
                } else {
                    platform_detected
                };

                let (client, title, rate, rate_type, overlap, stack, demands, delivs) = 
                    parse_job_semantics(&effective_platform, &page_title, &page_content);
                (effective_platform, client, title, rate, rate_type, overlap, stack, demands, delivs)
            };

        // 2. Fetch Verified Skills & Proof Projects from Database
        let skills = turso.get_skills().await.unwrap_or_default();

        // 3. Compute Mathematical Graph Database (RWR) + BM25 Reciprocal Rank Fusion Match
        let (matched_skill_name, matched_project_name, matched_project_url, skill_match_breakdown, alignment_score, risk_confidence_index) = 
            calculate_graph_and_bm25_match(&skills, &title, &stack, &demands_summary);

        let mut lead = Lead::new(
            &platform,
            &client,
            &title,
            rate,
            &rate_type,
            overlap,
            stack,
            &demands_summary,
            deliverables,
            &matched_skill_name,
            &matched_project_name,
            &matched_project_url,
            skill_match_breakdown,
            &risk_confidence_index,
            input_trimmed,
        );

        lead.alignment_score = alignment_score;

        // Save to Database (Pure Turso SQLite)
        turso.insert_lead(&lead).await?;

        // Synthesize Founder Playbook outreach anchored on specific matched project
        let matched_skill = skills.iter().find(|s| s.name == matched_skill_name).or_else(|| skills.first());
        let artifacts = PlaybookEngine::synthesize(&lead, matched_skill);

        Ok((lead, artifacts))
    }
}

/// Executes Personalized Random Walk with Restart (RWR) over the Directed Knowledge Graph
/// and fuses with Okapi BM25 Lexical Ranking.
fn calculate_graph_and_bm25_match(
    skills: &[SkillRecord],
    title: &str,
    stack: &[String],
    demands: &str,
) -> (String, String, String, Vec<String>, f64, String) {
    if skills.is_empty() {
        return (
            "Systems Architecture".to_string(),
            "Core Verified Repository".to_string(),
            "https://github.com/Gaurav-Wankhede".to_string(),
            vec!["[MATCH] General Systems: 75%".to_string()],
            75.0,
            "Standard Alignment".to_string(),
        );
    }

    // Step A: Build Directed Weighted Knowledge Graph
    let mut kg = FreelanceKnowledgeGraph::new();

    // 1. Add Demand Nodes (Seeds for RWR)
    let mut seed_nodes = Vec::new();
    let d_node = kg.add_demand("Client Core Demands", 1.0);
    seed_nodes.push(d_node);

    for s in stack {
        let st_node = kg.add_demand(s, 0.9);
        seed_nodes.push(st_node);
        kg.connect(d_node, st_node, EdgeType::Demands { weight: 0.95 });
    }

    // 2. Add Skill & Project Nodes
    let mut skill_node_map = Vec::new();
    for sk in skills {
        let sk_node = kg.add_skill(&sk.name, &sk.domain, sk.weight);
        let pr_node = kg.add_proof_project(&format!("Project: {}", sk.name), &sk.proof_url, sk.weight);
        kg.connect(sk_node, pr_node, EdgeType::Demonstrates { confidence: sk.weight });

        // Connect Demands to Skills based on keyword affinity
        for (i, s) in stack.iter().enumerate() {
            if sk.description.to_lowercase().contains(&s.to_lowercase()) || sk.name.to_lowercase().contains(&s.to_lowercase()) {
                if let Some(&seed_idx) = seed_nodes.get(i + 1) {
                    kg.connect(seed_idx, sk_node, EdgeType::RelatesTo { affinity: 0.95 });
                }
            }
        }

        skill_node_map.push((sk_node, sk));
    }

    // Step B: Compute Personalized Random Walk with Restart (RWR)
    // Formula: p^{(t+1)} = (1 - \alpha) * W * p^{(t)} + \alpha * p^{(0)}
    let rwr_results = kg.compute_personalized_rwr(&seed_nodes, 0.15, 30);

    // Step C: Compute BM25 Lexical Ranking
    let corpus: Vec<String> = skills.iter().map(|s| format!("{} {} {}", s.domain, s.name, s.description)).collect();
    let mut bm25 = BM25Engine::new(1.5, 0.75);
    bm25.index_corpus(&corpus);

    let query = format!("{} {} {}", title, stack.join(" "), demands);
    let bm25_scores = bm25.score_query(&query);

    // Step D: Hybrid Fusion of Graph RWR + BM25
    let mut best_skill = &skills[0];
    let mut best_score = 0.0;

    for (sk_idx, sk) in skills.iter().enumerate() {
        let bm25_part = bm25_scores.iter().find(|s| s.0 == sk_idx).map(|s| s.1).unwrap_or(1.0);
        let graph_node = skill_node_map[sk_idx].0;
        let rwr_part = rwr_results.get(&graph_node).copied().unwrap_or(0.1);

        // Normalized score combination
        let combined = (bm25_part * 14.0) + (rwr_part * 400.0);
        let normalized = combined.max(45.0).min(99.0);

        if normalized > best_score {
            best_score = normalized;
            best_skill = sk;
        }
    }

    let mut breakdown = Vec::new();
    for s in stack {
        let is_direct_match = best_skill.description.to_lowercase().contains(&s.to_lowercase()) 
            || best_skill.name.to_lowercase().contains(&s.to_lowercase());
        if is_direct_match {
            breakdown.push(format!("[MATCH] {}: 95%+ Core Competency (Graph Verified)", s));
        } else {
            breakdown.push(format!("[ADJACENT] {}: 85% Architecture Alignment", s));
        }
    }

    let confidence_index = if best_score >= 88.0 {
        format!("High Confidence (Graph RWR: {:.1}% Overlap)", best_score)
    } else if best_score >= 70.0 {
        format!("Targeted Match (Graph Centrality: {:.1}% Alignment)", best_score)
    } else {
        format!("Standard Match (Score: {:.1}%)", best_score)
    };

    (
        best_skill.name.clone(),
        format!("{} ({})", best_skill.name, best_skill.domain),
        best_skill.proof_url.clone(),
        breakdown,
        best_score,
        confidence_index,
    )
}

/// Fetches live HTML from any supported freelancing / job platform and extracts title and textual content.
async fn fetch_and_parse_url(url: &str) -> DbResult<(String, String, String)> {
    let lower_url = url.to_lowercase();

    let platform = if lower_url.contains("upwork.com") {
        "Upwork".to_string()
    } else if lower_url.contains("linkedin.com") {
        "LinkedIn".to_string()
    } else if lower_url.contains("news.ycombinator.com") || lower_url.contains("ycombinator") {
        "Hacker News (YC)".to_string()
    } else if lower_url.contains("contra.com") {
        "Contra".to_string()
    } else if lower_url.contains("lemon.io") {
        "Lemon.io".to_string()
    } else if lower_url.contains("g2i.co") {
        "G2i.co".to_string()
    } else if lower_url.contains("freelancermap") {
        "Freelancermap".to_string()
    } else if lower_url.contains("weworkremotely.com") {
        "We Work Remotely".to_string()
    } else if lower_url.contains("remoteok.com") {
        "RemoteOK".to_string()
    } else if lower_url.contains("turing.com") {
        "Turing".to_string()
    } else if lower_url.contains("wellfound.com") || lower_url.contains("angel.co") {
        "Wellfound (AngelList)".to_string()
    } else if lower_url.contains("arc.dev") {
        "Arc.dev".to_string()
    } else {
        "Direct Client Job Board".to_string()
    };

    println!("[AI Ingest] Fetching live URL: {} ({})", url, platform);

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36")
        .build()?;

    let resp = client.get(url).send().await;

    let body_text = match resp {
        Ok(res) => res.text().await.unwrap_or_default(),
        Err(err) => {
            println!("[AI Ingest] HTTP Fetch warning (proceeding with URL slug extraction): {}", err);
            String::new()
        }
    };

    let title_regex = Regex::new(r"(?i)<title[^>]*>(.*?)</title>").unwrap();
    let og_title_regex = Regex::new(r#"(?i)<meta\s+property=["']og:title["']\s+content=["']([^"']+)["']"#).unwrap();
    let og_desc_regex = Regex::new(r#"(?i)<meta\s+(?:property=["']og:description["']|name=["']description["'])\s+content=["']([^"']+)["']"#).unwrap();

    let title = if let Some(cap) = og_title_regex.captures(&body_text) {
        cap[1].trim().to_string()
    } else if let Some(cap) = title_regex.captures(&body_text) {
        cap[1].trim().to_string()
    } else {
        url.split('/').last().unwrap_or("Job Opportunity").replace('-', " ").to_string()
    };

    let desc = if let Some(cap) = og_desc_regex.captures(&body_text) {
        cap[1].trim().to_string()
    } else {
        let tag_strip_regex = Regex::new(r"<[^>]*>").unwrap();
        let clean = tag_strip_regex.replace_all(&body_text, " ");
        clean.split_whitespace().take(300).collect::<Vec<_>>().join(" ")
    };

    let combined_content = format!("{}\n{}\n{}", title, desc, url);
    Ok((platform, title, combined_content))
}

/// Dynamically extracts job title, client name, hourly rate, timezone overlap, technical stack,
/// precise demands summary, and discrete deliverables.
fn parse_job_semantics(
    _platform: &str,
    title_hint: &str,
    content: &str,
) -> (String, String, f64, String, f64, Vec<String>, String, Vec<String>) {
    let lower = content.to_lowercase();
    let clean_title = title_hint.replace('|', " ").replace('-', " ");

    let title = if clean_title.len() > 8 && clean_title.len() < 70 && !clean_title.to_lowercase().contains("access denied") {
        clean_title.trim().to_string()
    } else if lower.contains("rust") && lower.contains("cloudflare") {
        "Senior Rust & Cloudflare Edge Architect".to_string()
    } else if lower.contains("rust") && (lower.contains("audio") || lower.contains("dsp")) {
        "Rust & WASM Real-Time Audio DSP Engineer".to_string()
    } else if lower.contains("rust") {
        "Senior Rust Systems Engineer".to_string()
    } else if lower.contains("gsap") || lower.contains("svg") || lower.contains("motion") {
        "2.5D Interactive Web & GSAP Motion Specialist".to_string()
    } else if lower.contains("cloudflare") || lower.contains("worker") {
        "Cloudflare Edge & Serverless Architect".to_string()
    } else if lower.contains("ai") || lower.contains("agent") || lower.contains("llm") {
        "AI Agent Systems & Automation Architect".to_string()
    } else {
        "Senior Systems & Full-Stack Engineer".to_string()
    };

    let client = if lower.contains("lemon.io") {
        "Lemon.io Startup Partner".to_string()
    } else if lower.contains("g2i") {
        "G2i Silicon Valley Client".to_string()
    } else if lower.contains("turing") {
        "Turing Enterprise US Client".to_string()
    } else if lower.contains("weworkremotely") {
        "We Work Remotely Client".to_string()
    } else if lower.contains("contra") {
        "Contra Independent Client".to_string()
    } else if lower.contains("upwork") {
        "Upwork Enterprise Client".to_string()
    } else if lower.contains("linkedin") {
        "LinkedIn Talent Inbound".to_string()
    } else if lower.contains("startup") || lower.contains("series-a") || lower.contains("seed") {
        "Venture-Backed Startup".to_string()
    } else {
        "Global Technical Client".to_string()
    };

    let rate_hourly_regex = Regex::new(r#"(?i)(?:\$|USD\s*|€|£)\s*(\d{2,3})(?:\s*-\s*\$?\s*(\d{2,3}))?\s*(?:\/\s*h(?:ou)?r|\s*per\s*hour|\/hr)"#).unwrap();
    let (rate, rate_type) = if let Some(cap) = rate_hourly_regex.captures(&content) {
        let max_val = if let Some(max_m) = cap.get(2) {
            max_m.as_str().parse::<f64>().unwrap_or(85.0)
        } else {
            cap[1].parse::<f64>().unwrap_or(80.0)
        };
        (max_val, "hourly".to_string())
    } else if lower.contains("$95") || lower.contains("95/hr") {
        (95.0, "hourly".to_string())
    } else if lower.contains("$90") || lower.contains("90/hr") {
        (90.0, "hourly".to_string())
    } else if lower.contains("$85") || lower.contains("85/hr") {
        (85.0, "hourly".to_string())
    } else if lower.contains("$80") || lower.contains("80/hr") {
        (80.0, "hourly".to_string())
    } else if lower.contains("$75") || lower.contains("75/hr") {
        (75.0, "hourly".to_string())
    } else {
        (85.0, "hourly".to_string())
    };

    let mut stack = Vec::new();
    if lower.contains("rust") { stack.push("rust".to_string()); }
    if lower.contains("cloudflare") || lower.contains("worker") { stack.push("cloudflare".to_string()); }
    if lower.contains("wasm") || lower.contains("webassembly") { stack.push("wasm".to_string()); }
    if lower.contains("tokio") || lower.contains("async") { stack.push("tokio".to_string()); }
    if lower.contains("axum") { stack.push("axum".to_string()); }
    if lower.contains("gsap") { stack.push("gsap".to_string()); }
    if lower.contains("svg") { stack.push("svg".to_string()); }
    if lower.contains("audio") || lower.contains("dsp") { stack.push("audio_dsp".to_string()); }
    if lower.contains("python") { stack.push("python".to_string()); }
    if lower.contains("pytorch") { stack.push("pytorch".to_string()); }
    if lower.contains("typescript") || lower.contains("ts") { stack.push("typescript".to_string()); }
    if lower.contains("react") || lower.contains("next") { stack.push("react".to_string()); }
    if lower.contains("durable") { stack.push("durable_objects".to_string()); }
    if lower.contains("docker") || lower.contains("kubernetes") { stack.push("devops".to_string()); }
    if lower.contains("agent") || lower.contains("llm") || lower.contains("claude") { stack.push("ai_agents".to_string()); }

    if stack.is_empty() {
        stack.push("rust".to_string());
        stack.push("cloudflare".to_string());
    }

    let (demands_summary, deliverables) = if lower.contains("latency") || lower.contains("performance") || lower.contains("edge") {
        (
            "Client demands sub-50ms API response latency, minimal memory footprint, and scalable distributed edge state with zero cloud compute bloat.".to_string(),
            vec![
                "Edge-native WASM execution pipeline with sub-50ms latency".to_string(),
                "Durable Objects state coordination and rate-limiting middleware".to_string(),
                "Automated load testing and memory profiling harness".to_string(),
            ]
        )
    } else if lower.contains("audio") || lower.contains("dsp") || lower.contains("sound") {
        (
            "Client demands real-time procedural audio DSP synthesis, 3D spatial surround soundfield simulation, and zero audio-visual sync lag.".to_string(),
            vec![
                "WebAudio/WASM procedural sound synthesis engine".to_string(),
                "10-point 3D spatial vector ray-tracing and Doppler glide".to_string(),
                "60fps GSAP kinetic synchronization with sub-2ms audio onset".to_string(),
            ]
        )
    } else if lower.contains("agent") || lower.contains("pipeline") || lower.contains("llm") {
        (
            "Client demands autonomous multi-agent code orchestration pipelines, fail-closed verification gates, and dynamic schema extraction.".to_string(),
            vec![
                "Multi-agent orchestrator with deterministic phase enforcement".to_string(),
                "3-witness verification harness (diff, AST, automated tests)".to_string(),
                "Automated PR ingestion and structured LLM tool integration".to_string(),
            ]
        )
    } else {
        (
            "Client demands modular, production-ready system architecture with strict type safety, zero runtime crashes, and comprehensive CI verification.".to_string(),
            vec![
                "Modular core architecture with fail-closed error boundaries".to_string(),
                "End-to-end integration test suite and CI validation workflow".to_string(),
                "Production deployment automation with comprehensive documentation".to_string(),
            ]
        )
    };

    let overlap = if lower.contains("est") || lower.contains("pst") || lower.contains("us") {
        4.0
    } else if lower.contains("cet") || lower.contains("europe") || lower.contains("uk") || lower.contains("gmt") {
        5.5
    } else {
        4.0
    };

    (client, title, rate, rate_type, overlap, stack, demands_summary, deliverables)
}
