# Freelance Opportunity Intelligence Engine

A high-performance, Graph-Powered Freelance Opportunity Intelligence & Psychological Lead Generation Engine built in modern Rust (Edition 2024). It combines Directed Knowledge Graph algorithms (Personalized Random Walk with Restart), Okapi BM25 information retrieval, Turso SQLite database persistence, statutory Indian Tax & Forex telemetry (Rule 115 + Section 44ADA), and Founder Playbook conversion synthesis.

---

## 1. System Architecture

```
+---------------------------------------------------------------------------------------------------+
|                        INCOMING JOB LINK (LinkedIn, Upwork, HN, Contra, Web)                      |
+---------------------------------------------------------------------------------------------------+
                                                  |
                 +--------------------------------+-------------------------------+
                 |                                                                |
                 v                                                                v
   [PRECISE DEMANDS EXTRACTION]                                     [DUAL-CORPUS PROJECT MATCHING]
   • Core Technical Friction & Bottlenecks                          • BM25 Okapi Multi-Skill Scoring
   • Discrete Milestone Deliverables                                • Directed Knowledge Graph (RWR)
   • Rate, Platform, Timezone Overlap                               • GitHub Proof Project Anchor
                 |                                                                |
                 +--------------------------------+-------------------------------+
                                                  |
                                                  v
                               [LEAD RECORD IN TURSO SQLITE DB]
                               • Pure database operations (zero mock records)
                               • Alignment Score & Risk/Confidence Index
                               • Demands Summary & Deliverables Breakdown
                                                  |
                 +--------------------------------+-------------------------------+
                 |                                                                |
                 v                                                                v
   [FOUNDER PLAYBOOK SYNTHESIS]                                     [INDIAN TAX & FOREX TELEMETRY]
   • StoryBrand SB7 Cold Emails                                     • Section 44ADA (50% Deemed Profit)
   • High-Signal Direct Messages (<150 words)                       • New Tax Regime (Section 115BAC)
   • $100M Value Guarantee Proposals                                • Rule 115 SBI TTBR Conversion
                                                                    • GST LUT (0% IGST Export) & FEMA
```

---

## 2. Core Capabilities

### A. Graph Database & Algorithmic Scoring
* **Personalized Random Walk with Restart (RWR)**: Operates over a directed weighted graph ($\mathcal{G} = (\mathcal{V}, \mathcal{E}, \mathbf{W})$) with restart probability $\alpha = 0.15$ to propagate relevance from client demand seed nodes to verified skill and project nodes.
* **Okapi BM25**: Computes lexical relevance scores across verified skills corpus ($k_1 = 1.5, b = 0.75$).
* **Hybrid Score Fusion**: Normalizes graph network centrality and lexical frequency into a deterministic fit score.

### B. Multi-Platform Ingestion
* **Supported Platforms**: LinkedIn (`/jobs/view/`, `/posts/`), Upwork (`/jobs/~...`), Hacker News YC (`item?id=...`), Contra (`/opportunity/`), Lemon.io, Turing, G2i.co, Freelancermap, We Work Remotely, RemoteOK, and direct client job postings.
* **Semantic Parsing**: Automatically extracts client organization, role title, hourly/fixed rates, required technologies, friction points, and deliverables.
* **Structured JSON Support**: Accepts complete structured JSON payloads for automated AI agent integration (OpenCode, Claude Code, Codex).

### C. Founder Playbook Conversion Frameworks
* **StoryBrand SB7**: Positions the client as the hero and the engineer as the guide equipped with verified proof.
* **SPIN Selling**: Choreographs Situation, Problem, Implication, and Need-Payoff sequencing.
* **Alex Hormozi $100M Value Equation**: Packages technical proposals with milestone-based risk-reversal guarantees (100% money-back if benchmarks fail).

### D. Statutory Indian Tax & Forex Engine
* **Section 44ADA**: Presumptive taxation scheme up to Rs 75 Lakhs gross digital receipts (50% deemed profit, 50% tax-free deemed expenses, zero book-keeping / zero audit requirement).
* **Section 115BAC**: New Tax Regime bracket calculation and Section 87A rebate.
* **Rule 115 of Income Tax Rules**: Mandatory conversion using the State Bank of India (SBI) TT Buying Rate on the specified date.
* **GST on Export of Services**: 0% IGST under Letter of Undertaking (LUT - Form GST RFD-11) and FEMA Purpose Code `P0802`.

### E. Topcoat Web Analytics HUD
* Pure analytics, financial telemetry, and pitch copy viewer running on `http://localhost:3000`.
* Zero manual data entry forms in the GUI (all ingestion is handled via CLI / OpenCode).

---

## 3. Ingestion Schemas & Usage

### A. Ingest via URL or Text Brief (CLI / OpenCode)
```bash
./target/release/freelance-engine ingest --input "https://news.ycombinator.com/item?id=38870000"
```

### B. Ingest via Structured JSON Payload
```bash
./target/release/freelance-engine ingest --input '{
  "platform": "Hacker News (YC)",
  "client_name": "Distributed AI Infrastructure",
  "title": "Lead Rust & Edge State Engineer",
  "rate_usd": 110.0,
  "rate_type": "hourly",
  "timezone_overlap_hrs": 5.0,
  "demands": [
    "Scale multi-region edge database coordination",
    "Reduce p99 API latency below 35ms",
    "Implement zero-downtime consensus replication"
  ],
  "required_stack": ["rust", "cloudflare", "wasm", "axum", "tokio"],
  "deliverables": [
    "Distributed state sync engine on Cloudflare Workers",
    "High-throughput Axum edge router",
    "Sub-35ms benchmark suite & CI verification gates"
  ]
}'
```

---

## 4. CLI Command Reference

| Command | Arguments | Description |
| :--- | :--- | :--- |
| `serve` | `--port <PORT>` | Starts the Topcoat Web Analytics Dashboard on `localhost:3000` |
| `ingest` | `--input <URL/JSON>`, `--platform <NAME>` | Ingests a job link, calculates Graph RWR + BM25 match, and saves to DB |
| `pitch` | `--lead-id <UUID>` | Displays synthesized Cold Email, LinkedIn DM, and Technical Proposal |
| `tax` | `--gross-usd <USD>`, `--rate <INR>` | Computes Indian Income Tax (Sec 44ADA), Rule 115 SBI TTBR, and GST status |
| `finance` | `--monthly-gross-usd <USD>` | Shows real-time financial telemetry, AI tooling expense, and net margin |
| `skill-add` | `--domain <D>`, `--name <N>`, `--proof-url <URL>` | Registers a verified skill and GitHub proof project into the database |
| `skill-delete`| `--id <ID>` | Deletes a skill from the database |
| `skill-list` | - | Lists all verified skills and proof anchors |
| `lead-list` | `--status <STATUS>` | Lists all tracked pipeline opportunities |
| `audit` | `--query <QUERY>` | Performs a Graph RWR + BM25 alignment audit against verified skills |

---

## 5. Build & Installation

### Prerequisites
* Rust 1.85+ / 2024 Edition
* SQLite3 / LibSQL

### Compilation
```bash
# Check code without warnings
cargo check

# Build optimized release binary
cargo build --release

# Run binary
./target/release/freelance-engine --help
```

---

## 6. Database Storage

All records are persisted in local SQLite storage via `freelance_local.db`:
* `leads`: Tracked opportunities, extracted demands, deliverables, matched proof projects, and alignment scores.
* `skills`: User-managed verified skills, domain tags, weights, and GitHub proof URLs.
