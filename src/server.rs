use crate::db::{DbResult, TursoDb};
use crate::playbook::PlaybookEngine;
use crate::tax::IndianTaxEngine;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{Html, Json},
    routing::{delete, get, put},
    Router,
};
use serde::Deserialize;
use std::net::SocketAddr;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub turso: TursoDb,
}

#[derive(Debug, Deserialize)]
pub struct UpdateStatusRequest {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct TaxQuery {
    pub gross_usd: Option<f64>,
    pub usd_inr_rate: Option<f64>,
}

pub async fn start_server(turso: TursoDb, port: u16) -> DbResult<()> {
    let state = AppState { turso };

    let app = Router::new()
        .route("/", get(dashboard_html))
        .route("/api/leads", get(list_leads_api))
        .route("/api/leads/{id}/status", put(update_lead_status_api))
        .route("/api/leads/{id}/pitch", get(get_lead_pitch_api))
        .route("/api/leads/{id}", delete(delete_lead_api))
        .route("/api/skills", get(list_skills_api))
        .route("/api/stats", get(get_stats_api))
        .route("/api/tax", get(get_tax_api))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("\n[Server] Topcoat Analytics & Telemetry Dashboard running at: http://{}", addr);
    println!("[Server] Ingestion reserved for OpenCode / Claude Code / CLI (`freelance ingest`).");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn get_tax_api(Query(params): Query<TaxQuery>) -> (StatusCode, Json<serde_json::Value>) {
    let gross_usd = params.gross_usd.unwrap_or(0.0).max(0.0);
    let rate = params.usd_inr_rate.unwrap_or(86.5).max(1.0);
    let report = IndianTaxEngine::compute_tax(gross_usd, rate);
    (StatusCode::OK, Json(serde_json::to_value(report).unwrap()))
}

async fn get_lead_pitch_api(
    Path(id_str): Path<String>,
    State(state): State<AppState>,
) -> (StatusCode, Json<serde_json::Value>) {
    let Ok(id) = Uuid::parse_str(&id_str) else {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": "Invalid UUID" })));
    };

    let leads = state.turso.get_all_leads().await.unwrap_or_default();
    let skills = state.turso.get_skills().await.unwrap_or_default();

    if let Some(lead) = leads.iter().find(|l| l.id == id) {
        let artifacts = PlaybookEngine::synthesize(lead, skills.first());
        (StatusCode::OK, Json(serde_json::json!({
            "lead": lead,
            "artifacts": artifacts
        })))
    } else {
        (StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": "Lead not found" })))
    }
}

async fn list_leads_api(State(state): State<AppState>) -> (StatusCode, Json<serde_json::Value>) {
    match state.turso.get_all_leads().await {
        Ok(leads) => (StatusCode::OK, Json(serde_json::to_value(leads).unwrap())),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))),
    }
}

async fn list_skills_api(State(state): State<AppState>) -> (StatusCode, Json<serde_json::Value>) {
    match state.turso.get_skills().await {
        Ok(skills) => (StatusCode::OK, Json(serde_json::to_value(skills).unwrap())),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))),
    }
}

async fn get_stats_api(State(state): State<AppState>) -> (StatusCode, Json<serde_json::Value>) {
    match state.turso.get_db_stats().await {
        Ok(stats) => (StatusCode::OK, Json(serde_json::to_value(stats).unwrap())),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))),
    }
}

async fn update_lead_status_api(
    Path(id_str): Path<String>,
    State(state): State<AppState>,
    Json(payload): Json<UpdateStatusRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let Ok(id) = Uuid::parse_str(&id_str) else {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": "Invalid UUID" })));
    };

    match state.turso.update_lead_status(&id, &payload.status).await {
        Ok(_) => (StatusCode::OK, Json(serde_json::json!({ "success": true, "status": payload.status }))),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))),
    }
}

async fn delete_lead_api(
    Path(id_str): Path<String>,
    State(state): State<AppState>,
) -> (StatusCode, Json<serde_json::Value>) {
    let Ok(id) = Uuid::parse_str(&id_str) else {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": "Invalid UUID" })));
    };

    match state.turso.delete_lead(&id).await {
        Ok(_) => (StatusCode::OK, Json(serde_json::json!({ "deleted": true }))),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({ "error": e.to_string() }))),
    }
}

async fn dashboard_html() -> Html<&'static str> {
    Html(r#"
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Freelance Intelligence Engine -- Pure Analytics & Telemetry HUD</title>
  <script src="https://cdn.tailwindcss.com"></script>
  <style>
    @import url('https://fonts.googleapis.com/css2?family=Inter:wght@400;600;700;800;900&family=JetBrains+Mono:wght@500;700;800&family=Space+Grotesk:wght@700;800&display=swap');
    body { font-family: 'Inter', sans-serif; background-color: #06070B; color: #F1F5F9; }
    .mono { font-family: 'JetBrains Mono', monospace; }
    .font-space { font-family: 'Space Grotesk', sans-serif; }
    .glow-cyan { box-shadow: 0 0 30px rgba(0, 245, 255, 0.15); }
    .glow-emerald { box-shadow: 0 0 30px rgba(16, 185, 129, 0.15); }
    .glow-purple { box-shadow: 0 0 30px rgba(168, 85, 247, 0.15); }
  </style>
</head>
<body class="p-6 md:p-10 min-h-screen">
  <div class="max-w-7xl mx-auto space-y-8">
    
    <!-- Top Header -->
    <header class="flex flex-col md:flex-row justify-between items-start md:items-center pb-6 border-b border-slate-800 gap-4">
      <div>
        <div class="flex items-center gap-3">
          <div class="w-3 h-3 rounded-full bg-emerald-500 shadow-[0_0_12px_#10B981] animate-pulse"></div>
          <span class="mono text-xs text-emerald-400 font-bold uppercase tracking-wider">Topcoat // Precise Analytics & Project Matching HUD</span>
        </div>
        <h1 class="text-3xl md:text-4xl font-extrabold text-white font-space mt-1">
          Freelance Pipeline & <span class="bg-gradient-to-r from-cyan-400 to-emerald-400 bg-clip-text text-transparent">Project Fit Analytics</span>
        </h1>
      </div>
      <div class="flex flex-wrap gap-3 mono text-xs">
        <div class="bg-slate-900/90 border border-slate-800 rounded-xl px-4 py-2 flex items-center gap-2">
          <span class="text-slate-400">Ingestion Mode:</span> <span class="text-cyan-400 font-bold">OpenCode / CLI (`freelance ingest`)</span>
        </div>
        <div class="bg-slate-900/90 border border-slate-800 rounded-xl px-4 py-2 flex items-center gap-2">
          <span class="text-slate-400">Matching Engine:</span> <span class="text-emerald-400 font-bold">BM25 + GitHub Proof Anchors</span>
        </div>
      </div>
    </header>

    <!-- Financial Telemetry HUD -->
    <section class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-5">
      <div class="bg-slate-900/80 border border-cyan-500/30 rounded-2xl p-6 glow-cyan flex flex-col justify-between">
        <div class="text-slate-400 text-xs mono uppercase font-semibold">Active Monthly Retainers</div>
        <div id="statMonthlyGross" class="text-3xl font-black text-cyan-400 font-space mt-2">$0.00</div>
        <div id="statMonthlyINR" class="text-xs text-slate-400 mt-1 mono">Rs 0 / month (@ Rs 86.5/$)</div>
      </div>
      <div class="bg-slate-900/80 border border-emerald-500/30 rounded-2xl p-6 glow-emerald flex flex-col justify-between">
        <div class="text-slate-400 text-xs mono uppercase font-semibold">Net Take-Home Profit</div>
        <div id="statNetINR" class="text-3xl font-black text-emerald-400 font-space mt-2">Rs 0</div>
        <div id="statNetMargin" class="text-xs text-emerald-400 mt-1 mono font-bold">0.0% Net Margin</div>
      </div>
      <div class="bg-slate-900/80 border border-purple-500/30 rounded-2xl p-6 glow-purple flex flex-col justify-between">
        <div class="text-slate-400 text-xs mono uppercase font-semibold">AI Tooling Expense</div>
        <div id="statAiTools" class="text-3xl font-black text-purple-400 font-space mt-2">$0.00</div>
        <div class="text-xs text-slate-400 mt-1 mono">OpenCode + Codex Tooling</div>
      </div>
      <div class="bg-slate-900/80 border border-amber-500/30 rounded-2xl p-6 glow-amber flex flex-col justify-between">
        <div class="text-slate-400 text-xs mono uppercase font-semibold">Database Pipeline</div>
        <div id="statPipelineCount" class="text-3xl font-black text-amber-400 font-space mt-2">0 Leads</div>
        <div id="statPipelineValue" class="text-xs text-slate-400 mt-1 mono font-bold">$0.00/hr Avg Rate</div>
      </div>
    </section>

    <!-- INDIAN TAX & FOREX STATUTORY CONVERSION (RULE 115) TELEMETRY PANEL -->
    <section class="bg-slate-900/90 border border-emerald-500/30 rounded-3xl p-6 md:p-8 space-y-6">
      <div class="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 pb-4 border-b border-slate-800">
        <div>
          <span class="mono text-[10px] text-emerald-400 bg-emerald-500/10 px-2.5 py-1 rounded-full border border-emerald-500/20 uppercase font-bold">
            Statutory Engine: Rule 115 (SBI TTBR) + Section 44ADA + New Tax Regime (Section 115BAC) + GST LUT
          </span>
          <h2 class="text-2xl font-extrabold text-white font-space mt-2">
            Forex Currency Conversion & Indian Tax Telemetry
          </h2>
        </div>
        <div class="flex items-center gap-2 mono text-xs">
          <label class="text-slate-400">Target Annual Gross USD:</label>
          <input id="taxInputUsd" type="number" min="0" value="60000" oninput="loadTaxData()" class="bg-slate-800 border border-slate-700 rounded-lg px-3 py-1.5 text-white w-28 font-bold">
        </div>
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4 mono text-xs">
        <div class="bg-slate-800/80 p-4 rounded-xl border border-slate-700 space-y-1">
          <div class="text-slate-400">Statutory Taxable Turnover (Rule 115)</div>
          <div id="taxGrossInr" class="text-lg font-bold text-white">Rs 0</div>
          <div id="taxSbiRate" class="text-[11px] text-cyan-400 font-semibold">SBI TTBR: Rs 0.00 / USD</div>
        </div>

        <div class="bg-slate-800/80 p-4 rounded-xl border border-slate-700 space-y-1">
          <div class="text-slate-400">Deemed Taxable Profit (50%)</div>
          <div id="taxDeemedProfit" class="text-lg font-bold text-emerald-400">Rs 0</div>
          <div class="text-[11px] text-slate-400">Remaining 50% Tax-Free</div>
        </div>

        <div class="bg-slate-800/80 p-4 rounded-xl border border-slate-700 space-y-1">
          <div class="text-slate-400">Total Tax Payable (incl. Cess)</div>
          <div id="taxTotalPayable" class="text-lg font-bold text-red-400">Rs 0</div>
          <div id="taxEffectiveRate" class="text-[11px] text-amber-400 font-bold">Effective Rate: 0.0%</div>
        </div>

        <div class="bg-slate-800/80 p-4 rounded-xl border border-slate-700 space-y-1">
          <div class="text-slate-400">Net Post-Tax In-Hand Cash</div>
          <div id="taxNetInHand" class="text-lg font-bold text-emerald-400">Rs 0</div>
          <div id="taxNetMonthly" class="text-[11px] text-emerald-300 font-bold">Rs 0 / month</div>
        </div>
      </div>

      <!-- Payment Gateway & Inward Remittance Friction Matrix -->
      <div class="space-y-3">
        <h3 class="text-sm font-bold text-white mono uppercase">[Forex Gateway Realization Comparison]</h3>
        <div class="overflow-x-auto">
          <table class="w-full text-left text-xs text-slate-300 mono bg-slate-950 rounded-xl overflow-hidden border border-slate-800">
            <thead class="bg-slate-800/80 text-slate-400 uppercase">
              <tr>
                <th class="p-3">Remittance Channel</th>
                <th class="p-3">Total Friction (Fee + Spread)</th>
                <th class="p-3">Est. Realized In-Hand (INR)</th>
                <th class="p-3">Friction Loss (INR)</th>
                <th class="p-3">FIRA / EDPMS Compliance</th>
              </tr>
            </thead>
            <tbody id="gatewayTable" class="divide-y divide-slate-800">
              <!-- Dynamically populated -->
            </tbody>
          </table>
        </div>
      </div>
    </section>

    <!-- Live Pipeline Table & Filter Tabs (Pure Analytics / Status Management) -->
    <section class="bg-slate-900/90 border border-slate-800 rounded-2xl p-6 md:p-8 space-y-6">
      <div class="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4 pb-4 border-b border-slate-800">
        <div class="flex items-center gap-3">
          <h2 class="text-2xl font-extrabold text-white font-space">
            <span>[Pipeline]</span> Precise Client Demands & Project Fit (Ingested via OpenCode / CLI)
          </h2>
          <span id="badgeTotalLeads" class="mono text-xs bg-slate-800 text-slate-300 px-2.5 py-0.5 rounded-full border border-slate-700">0</span>
        </div>
        
        <!-- Status Filter Tabs -->
        <div class="flex flex-wrap gap-1.5 mono text-xs">
          <button onclick="filterStatus('all')" class="filter-tab active bg-cyan-500 text-slate-950 font-bold px-3 py-1.5 rounded-lg transition" data-status="all">All</button>
          <button onclick="filterStatus('lead')" class="filter-tab bg-slate-800 hover:bg-slate-700 text-slate-300 px-3 py-1.5 rounded-lg transition" data-status="lead">Leads</button>
          <button onclick="filterStatus('applied')" class="filter-tab bg-slate-800 hover:bg-slate-700 text-slate-300 px-3 py-1.5 rounded-lg transition" data-status="applied">Applied</button>
          <button onclick="filterStatus('active')" class="filter-tab bg-slate-800 hover:bg-slate-700 text-slate-300 px-3 py-1.5 rounded-lg transition" data-status="active">Active Retainers</button>
        </div>
      </div>

      <!-- Dynamic Table with Demands & Project Match -->
      <div class="overflow-x-auto">
        <table class="w-full text-left text-sm text-slate-300">
          <thead class="text-xs uppercase bg-slate-800/80 text-slate-400 mono">
            <tr>
              <th class="p-3">Platform</th>
              <th class="p-3">Client / Title / Core Demands</th>
              <th class="p-3">Rate</th>
              <th class="p-3">Matched Project Anchor</th>
              <th class="p-3">Fit Score</th>
              <th class="p-3">Status</th>
              <th class="p-3 text-right">Analytics & Pitch</th>
            </tr>
          </thead>
          <tbody id="leadsTable" class="divide-y divide-slate-800/80">
            <!-- Dynamically populated from Database -->
          </tbody>
        </table>
      </div>

      <div class="pt-4 border-t border-slate-800 flex flex-col sm:flex-row justify-between items-center text-xs mono text-slate-500 gap-2">
        <div class="flex items-center gap-2">
          <div class="w-2 h-2 rounded-full bg-emerald-400"></div>
          <span>Turso SQLite Storage: <span class="text-emerald-400 font-bold">freelance_local.db</span></span>
        </div>
        <div>CLI Ingestion: <code class="text-cyan-400">./target/release/freelance-engine ingest --input "&lt;URL&gt;"</code></div>
      </div>
    </section>

    <!-- Verified Skills Table (Read-Only Corpus) -->
    <section class="bg-slate-900/90 border border-slate-800 rounded-2xl p-6 md:p-8 space-y-6">
      <div class="flex flex-col sm:flex-row justify-between items-start sm:items-center gap-4">
        <div>
          <h2 class="text-2xl font-extrabold text-white font-space flex items-center gap-2">
            <span>[Skills]</span> Verified Skills & Proof Repositories (BM25 Match Corpus)
          </h2>
          <p class="text-sm text-slate-400 mt-1">
            Managed via CLI (<code class="text-emerald-400 mono">freelance skill-add</code>) and queried for every incoming lead.
          </p>
        </div>
      </div>

      <div class="overflow-x-auto">
        <table class="w-full text-left text-sm text-slate-300">
          <thead class="text-xs uppercase bg-slate-800/80 text-slate-400 mono">
            <tr>
              <th class="p-3">Domain</th>
              <th class="p-3">Skill</th>
              <th class="p-3">BM25 Description</th>
              <th class="p-3">Proof Project URL</th>
            </tr>
          </thead>
          <tbody id="skillsTable" class="divide-y divide-slate-800/80">
            <!-- Dynamically loaded from skills table -->
          </tbody>
        </table>
      </div>
    </section>

  </div>

  <!-- Founder Playbook & Precise Analytics Modal -->
  <div id="pitchModal" class="hidden fixed inset-0 bg-black/80 backdrop-blur-md z-50 flex items-center justify-center p-4">
    <div class="bg-slate-900 border border-slate-700 rounded-3xl max-w-4xl w-full max-h-[90vh] overflow-y-auto p-6 md:p-8 space-y-6">
      <div class="flex justify-between items-start border-b border-slate-800 pb-4">
        <div>
          <span class="mono text-[10px] text-cyan-400 bg-cyan-500/10 px-2.5 py-1 rounded-full border border-cyan-500/20 uppercase font-bold">
            Lead Demands & Project Match Analytics
          </span>
          <h2 id="modalLeadTitle" class="text-2xl font-extrabold text-white font-space mt-1">Pitch Copy</h2>
        </div>
        <button onclick="document.getElementById('pitchModal').classList.add('hidden')" class="text-slate-400 hover:text-white mono text-lg">X</button>
      </div>

      <!-- Precise Demands & Project Match Telemetry -->
      <div class="bg-slate-950 p-4 rounded-xl border border-slate-800 space-y-3 mono text-xs">
        <div class="text-slate-300 font-bold uppercase text-emerald-400">[Client Demands Analysis & Friction Points]</div>
        <div id="modalDemandsText" class="text-slate-300 leading-relaxed"></div>
        <div class="text-slate-300 font-bold uppercase text-cyan-400 mt-2">[Deliverables Scope]</div>
        <div id="modalDeliverablesText" class="text-slate-400"></div>
        <div class="text-slate-300 font-bold uppercase text-purple-400 mt-2">[Matched Project & Skill Breakdown]</div>
        <div id="modalBreakdownText" class="text-slate-300"></div>
      </div>

      <!-- Cold Email Tab -->
      <div class="space-y-2">
        <div class="flex justify-between items-center">
          <span class="text-xs mono uppercase text-slate-400 font-bold">Cold Email (StoryBrand SB7 + SPIN)</span>
          <button onclick="copyText('modalEmailBody')" class="text-xs mono bg-cyan-500 hover:bg-cyan-400 text-slate-950 font-bold px-3 py-1 rounded-lg transition">
            Copy Cold Email
          </button>
        </div>
        <div id="modalEmailSubject" class="text-xs mono font-bold text-yellow-400 bg-slate-800/80 p-2.5 rounded-lg border border-slate-700"></div>
        <pre id="modalEmailBody" class="text-xs mono text-slate-200 bg-slate-950 p-4 rounded-xl border border-slate-800 whitespace-pre-wrap leading-relaxed"></pre>
      </div>

      <!-- LinkedIn DM Tab -->
      <div class="space-y-2">
        <div class="flex justify-between items-center">
          <span class="text-xs mono uppercase text-slate-400 font-bold">LinkedIn / X / HN Direct Message (&lt;150 words)</span>
          <button onclick="copyText('modalDmBody')" class="text-xs mono text-white font-bold px-3 py-1 rounded-lg transition bg-purple-600 hover:bg-purple-500">
            Copy DM
          </button>
        </div>
        <pre id="modalDmBody" class="text-xs mono text-slate-200 bg-slate-950 p-4 rounded-xl border border-slate-800 whitespace-pre-wrap leading-relaxed"></pre>
      </div>

      <!-- Technical Proposal Tab -->
      <div class="space-y-2">
        <div class="flex justify-between items-center">
          <span class="text-xs mono uppercase text-slate-400 font-bold">Technical Roadmap & $100M Value Guarantee</span>
          <button onclick="copyText('modalProposalBody')" class="text-xs mono bg-emerald-500 hover:bg-emerald-400 text-slate-950 font-bold px-3 py-1 rounded-lg transition">
            Copy Proposal
          </button>
        </div>
        <pre id="modalProposalBody" class="text-xs mono text-slate-200 bg-slate-950 p-4 rounded-xl border border-slate-800 whitespace-pre-wrap leading-relaxed"></pre>
      </div>
    </div>
  </div>

  <!-- Dynamic Dashboard Logic -->
  <script>
    let allLeads = [];
    let currentFilter = 'all';

    async function loadData() {
      const resLeads = await fetch('/api/leads');
      allLeads = await resLeads.json();

      const resStats = await fetch('/api/stats');
      const stats = await resStats.json();

      const resSkills = await fetch('/api/skills');
      const skills = await resSkills.json();

      document.getElementById('statMonthlyGross').textContent = `$${stats.monthly_gross_usd.toLocaleString('en-US', { minimumFractionDigits: 2 })}`;
      document.getElementById('statMonthlyINR').textContent = `approx Rs ${Math.round(stats.monthly_gross_inr).toLocaleString('en-IN')} / mo`;
      document.getElementById('statNetMargin').textContent = `${stats.net_margin_percent.toFixed(1)}% Net Margin`;
      document.getElementById('statNetINR').textContent = `Rs ${Math.round(stats.net_take_home_inr).toLocaleString('en-IN')} Net Profit`;
      document.getElementById('statAiTools').textContent = stats.ai_tools_expense_usd > 0 ? `-$${stats.ai_tools_expense_usd.toFixed(2)}` : '$0.00';
      document.getElementById('statPipelineCount').textContent = `${stats.total_leads} Leads (${stats.active_retainers} Active)`;
      document.getElementById('statPipelineValue').textContent = `$${stats.avg_hourly_rate.toFixed(0)}/hr Avg Pipeline Rate`;
      document.getElementById('badgeTotalLeads').textContent = stats.total_leads;

      renderTable();
      renderSkills(skills);
      await loadTaxData();
    }

    async function loadTaxData() {
      const rawInput = document.getElementById('taxInputUsd').value.trim();
      const parsed = parseFloat(rawInput);
      const usdVal = (isNaN(parsed) || rawInput === '') ? 0.0 : Math.max(0.0, parsed);

      const res = await fetch(`/api/tax?gross_usd=${usdVal}&usd_inr_rate=86.5`);
      const tax = await res.json();

      document.getElementById('taxGrossInr').textContent = `Rs ${Math.round(tax.gross_annual_inr_rule_115).toLocaleString('en-IN')}`;
      document.getElementById('taxSbiRate').textContent = `SBI TTBR: Rs ${tax.sbi_tt_buying_rate.toFixed(2)} / USD (Rule 115)`;
      document.getElementById('taxDeemedProfit').textContent = `Rs ${Math.round(tax.deemed_taxable_profit_inr).toLocaleString('en-IN')}`;
      document.getElementById('taxTotalPayable').textContent = `Rs ${Math.round(tax.total_tax_payable_inr).toLocaleString('en-IN')}`;
      document.getElementById('taxEffectiveRate').textContent = `Effective Tax Rate: ${tax.effective_tax_rate_on_gross_percent.toFixed(2)}%`;
      document.getElementById('taxNetInHand').textContent = `Rs ${Math.round(tax.net_annual_post_tax_inr).toLocaleString('en-IN')} ($${Math.round(tax.net_annual_post_tax_usd).toLocaleString('en-US')})`;
      document.getElementById('taxNetMonthly').textContent = `approx Rs ${Math.round(tax.net_monthly_post_tax_inr).toLocaleString('en-IN')} / month in hand`;

      const gwBody = document.getElementById('gatewayTable');
      gwBody.innerHTML = '';
      tax.gateway_options.forEach(g => {
        const tr = document.createElement('tr');
        tr.className = 'hover:bg-slate-900 transition';
        tr.innerHTML = `
          <td class="p-3 font-bold text-white">${g.channel_name}</td>
          <td class="p-3 text-amber-400 font-bold">${(g.platform_fee_percent + g.fx_spread_percent).toFixed(1)}%</td>
          <td class="p-3 text-emerald-400 font-bold">Rs ${Math.round(g.estimated_realized_inr).toLocaleString('en-IN')}</td>
          <td class="p-3 text-red-400 font-bold">-Rs ${Math.round(g.fee_loss_inr).toLocaleString('en-IN')}</td>
          <td class="p-3 text-[11px] text-slate-400">${g.fira_automation}</td>
        `;
        gwBody.appendChild(tr);
      });
    }

    function renderTable() {
      const filtered = currentFilter === 'all' ? allLeads : allLeads.filter(l => l.status === currentFilter);
      const tbody = document.getElementById('leadsTable');
      tbody.innerHTML = '';

      if (filtered.length === 0) {
        tbody.innerHTML = `<tr><td colspan="7" class="p-8 text-center text-slate-500 mono text-xs">Database table is empty. Ingest leads using 'freelance ingest --input &lt;URL&gt;' in OpenCode/CLI.</td></tr>`;
        return;
      }

      filtered.forEach(l => {
        const tr = document.createElement('tr');
        tr.className = 'hover:bg-slate-800/50 transition';
        tr.innerHTML = `
          <td class="p-3 mono font-bold text-cyan-400">${l.platform}</td>
          <td class="p-3">
            <div class="font-bold text-white">${l.title}</div>
            <div class="text-xs text-slate-400">${l.client_name} • <span class="mono text-slate-500">${l.required_stack.join(', ')}</span></div>
            <div class="text-[11px] text-slate-500 italic mt-1">${l.demands_summary || 'Standard systems architecture demands'}</div>
          </td>
          <td class="p-3 font-bold text-emerald-400 mono">$${l.rate_usd}/hr</td>
          <td class="p-3 mono text-xs">
            <div class="text-cyan-300 font-bold">${l.matched_project_name || 'Core Repo'}</div>
            <a href="${l.matched_project_url}" target="_blank" class="text-[10px] text-slate-400 hover:text-cyan-400 underline">Proof URL</a>
          </td>
          <td class="p-3">
            <span class="mono text-xs px-2 py-1 rounded bg-emerald-500/10 border border-emerald-500/30 text-emerald-400 font-bold">
              ${l.alignment_score.toFixed(1)}%
            </span>
          </td>
          <td class="p-3">
            <select onchange="updateStatus('${l.id}', this.value)" class="bg-slate-800 border border-slate-700 text-xs rounded-lg px-2.5 py-1 text-slate-200 focus:border-cyan-400 outline-none">
              <option value="lead" ${l.status === 'lead' ? 'selected' : ''}>Lead</option>
              <option value="applied" ${l.status === 'applied' ? 'selected' : ''}>Applied</option>
              <option value="interviewing" ${l.status === 'interviewing' ? 'selected' : ''}>Interviewing</option>
              <option value="active" ${l.status === 'active' ? 'selected' : ''}>Active Retainer</option>
              <option value="completed" ${l.status === 'completed' ? 'selected' : ''}>Completed</option>
            </select>
          </td>
          <td class="p-3 text-right flex items-center justify-end gap-2">
            <button onclick="openPitchModal('${l.id}')" class="text-xs bg-cyan-500/20 hover:bg-cyan-500/30 text-cyan-300 mono px-3 py-1 rounded-lg border border-cyan-500/30 font-bold transition">
              View Analytics & Pitch
            </button>
            <button onclick="deleteLead('${l.id}')" class="text-xs text-red-400 hover:text-red-300 mono bg-red-500/10 hover:bg-red-500/20 px-2 py-1 rounded-lg border border-red-500/20 transition">X</button>
          </td>
        `;
        tbody.appendChild(tr);
      });
    }

    async function openPitchModal(leadId) {
      const res = await fetch(`/api/leads/${leadId}/pitch`);
      const data = await res.json();
      const lead = data.lead;
      const pitch = data.artifacts;

      document.getElementById('modalLeadTitle').textContent = `${lead.title} -- ${lead.client_name}`;
      document.getElementById('modalDemandsText').textContent = lead.demands_summary;
      document.getElementById('modalDeliverablesText').textContent = lead.deliverables.join(' | ');
      document.getElementById('modalBreakdownText').textContent = `${lead.matched_project_name} -> ${lead.skill_match_breakdown.join(' • ')}`;
      
      document.getElementById('modalEmailSubject').textContent = `Subject: ${pitch.cold_email_subject}`;
      document.getElementById('modalEmailBody').textContent = pitch.cold_email_body;
      document.getElementById('modalDmBody').textContent = pitch.direct_message_linkedin;
      document.getElementById('modalProposalBody').textContent = pitch.technical_proposal_plan;

      document.getElementById('pitchModal').classList.remove('hidden');
    }

    function copyText(elementId) {
      const text = document.getElementById(elementId).textContent;
      navigator.clipboard.writeText(text);
      alert('Copied to clipboard.');
    }

    function renderSkills(skills) {
      const tbody = document.getElementById('skillsTable');
      tbody.innerHTML = '';

      if (skills.length === 0) {
        tbody.innerHTML = `<tr><td colspan="4" class="p-6 text-center text-slate-500 mono text-xs">No skills registered in database. Use 'freelance skill-add' in CLI.</td></tr>`;
        return;
      }

      skills.forEach(s => {
        const tr = document.createElement('tr');
        tr.className = 'hover:bg-slate-800/50 transition';
        tr.innerHTML = `
          <td class="p-3 mono font-bold text-cyan-400">${s.domain}</td>
          <td class="p-3 font-bold text-white">${s.name}</td>
          <td class="p-3 text-xs text-slate-400">${s.description}</td>
          <td class="p-3 text-xs mono"><a href="${s.proof_url}" target="_blank" class="text-cyan-400 underline">${s.proof_url}</a></td>
        `;
        tbody.appendChild(tr);
      });
    }

    function filterStatus(status) {
      currentFilter = status;
      document.querySelectorAll('.filter-tab').forEach(t => {
        if (t.getAttribute('data-status') === status) {
          t.className = 'filter-tab active bg-cyan-500 text-slate-950 font-bold px-3 py-1.5 rounded-lg transition';
        } else {
          t.className = 'filter-tab bg-slate-800 hover:bg-slate-700 text-slate-300 px-3 py-1.5 rounded-lg transition';
        }
      });
      renderTable();
    }

    async function updateStatus(id, newStatus) {
      const res = await fetch(`/api/leads/${id}/status`, {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ status: newStatus })
      });
      if (res.ok) loadData();
    }

    async function deleteLead(id) {
      if (confirm('Delete this opportunity from Turso DB?')) {
        const res = await fetch(`/api/leads/${id}`, { method: 'DELETE' });
        if (res.ok) loadData();
      }
    }

    loadData();
  </script>
</body>
</html>
    "#)
}
