# AGENTS.md — Freelance Intelligence & Opportunity System Harness

## 1. System Operating Imperatives & Philosophy

1. Zero Mock Data / Zero Static Examples Law:
   - The orchestrator and all executing subagents MUST NEVER insert, generate, or rely on mock records, fake client names, placeholder hourly rates, or static sample prompts.
   - All state, financial metrics, opportunity pipelines, and skill matrices are derived 100% dynamically from live database queries (Turso SQLite `freelance_local.db`) or incoming real-world URL briefs.

2. Pure Dynamic Action Imperatives:
   - Every user instruction is treated as a deterministic execution command.
   - Gate verdicts are action directives, never blockers. If a tool or process requires inputs, resolve against the live database or compute dynamically from first principles.

3. Zero Emoji Directive:
   - Absolute ban on emojis across all CLI outputs, logs, database records, synthesized pitch copy, web UI templates, and generated agent artifacts.

4. Modern Rust 2024 Engineering Standards:
   - Pure modern Rust (Edition 2024, Rust 1.100.0+ / nightly).
   - Zero `mod.rs` files (hierarchical `foo/bar.rs` module structure).
   - Zero compiler warnings (`cargo check` and `cargo build --release` must exit with code 0 and 0 warnings).
   - Thread-safe error handling via `DbResult<T>` (`Box<dyn std::error::Error + Send + Sync>`).

---

## 2. Ingestion & Lead Generation Pipeline

When handling job opportunities from Hacker News, Lemon.io, G2i, Contra, Turing, Toptal, We Work Remotely, or direct client briefs:

1. Dynamic Semantic Entity Extraction:
   - For any arbitrary incoming job text or URL $T$, dynamically extract:
     - Client Organization / Entity ($E$)
     - Core Technical Friction / Pain Point ($T_{\text{friction}}$)
     - Budget / Rate Bandwidth ($R_{\text{usd}}$)
     - Timezone Overlap Requirement ($T_{\text{overlap}}$)
     - Required Technical Stack ($S_{\text{req}}$)

2. Mathematical BM25 Alignment & Knowledge Graph Scoring:
   - Query verified skills in `skills` table dynamically.
   - Compute Okapi BM25 score against indexed skill corpus:
     $$\text{Score}(D, Q) = \sum_{i=1}^N \text{IDF}(q_i) \cdot \frac{f(q_i, D) \cdot (k_1 + 1)}{f(q_i, D) + k_1 \cdot \left(1 - b + b \cdot \frac{|D|}{\text{avgdl}}\right)}$$
     where $k_1 = 1.5$, $b = 0.75$.
   - Scale alignment fit percentage dynamically: $\text{Fit} = \min(98.5, \max(35.0, \text{Score} \times 25.0))$.

3. Database Insertion:
   - Insert dynamically extracted record into Turso SQLite `leads` table via:
     `freelance ingest --input "<URL_OR_TEXT>"` or pure SQL parameter bindings.

---

## 3. Founder Playbook Conversion Synthesis Protocol

Every synthesized outreach artifact must strictly execute the relevant Founder Playbook psychological frameworks without template filler:

1. Cold Email (StoryBrand SB7 + SPIN Selling):
   - Hero: The Client (never center yourself as hero).
   - Guide: You (empathy + authority backed by real proof URL).
   - Structure:
     - Situation / Trigger (Direct reference to specific codebase / architectural bottleneck).
     - Problem / Implication (Financial, latency, or throughput cost of inaction).
     - Need-Payoff Plan (Concrete 3-step technical execution plan).
     - Call to Action (Low-friction 15-minute alignment call).

2. Direct Message (<150 Words for LinkedIn / X / HN):
   - High-signal hook citing exact repository or tech stack.
   - Proof point link (GitHub / live deployment).
   - Frictionless, pressure-free next step.

3. Technical Proposal & Alex Hormozi $100M Value Guarantee:
   - Dream Outcome: Complete production delivery within agreed sprint.
   - Perceived Likelihood: High-confidence roadmap with automated testing and continuous CI verification.
   - Time Delay & Effort: Reduced to near zero through autonomous agent workflows.
   - Risk Reversal Guarantee: 100% milestone-gated signoff with zero billing on failed deliverables.

---

## 4. Statutory Indian Tax & Forex Currency Conversion Engine

When evaluating project finances, retainer rates, or annual revenue:

1. Presumptive Taxation Scheme (Section 44ADA):
   - Gross foreign receipts ceiling: Rs 75,00,000 (Rs 75 Lakhs) for digital remittances.
   - Deemed taxable profit: Exactly 50% of gross turnover.
   - Deemed business expense: Exactly 50% of gross turnover (exempt from accounting books under Section 44AA and tax audit under Section 44AB).

2. New Tax Regime (Section 115BAC):
   - Slabs applied strictly to the 50% deemed profit.
   - Section 87A rebate applied dynamically if net taxable profit is within threshold.
   - Health & Education Cess: 4% on net income tax payable.

3. Statutory Currency Conversion (Rule 115):
   - Must legally use the Telegraphic Transfer Buying Rate (TTBR) of the State Bank of India (SBI) on the last day of the month preceding receipt.
   - Section 43AA foreign exchange gain/loss accounting on realization delta.

4. Export of Services & GST Compliance (Section 16 IGST Act):
   - Mandatory GST registration when gross annual turnover exceeds Rs 20 Lakhs.
   - Annual Letter of Undertaking (LUT - Form GST RFD-11) for 0% IGST zero-rated exports.
   - Mandatory FEMA Purpose Code: `P0802` (Software consultancy) / `P0803` (IT services).
   - Retention of Foreign Inward Remittance Advice (FIRA / FIRC) for statutory audit trail.

---

## 5. Tooling & CLI Reference

```bash
# Ingest job brief or link (OpenCode / Claude Code / Codex / CLI)
freelance ingest --input "<URL_OR_BRIEF>"

# View generated pitch copy for a specific lead
freelance pitch --lead-id <UUID>

# Run Indian tax and Rule 115 Forex calculation
freelance tax --gross-usd <AMOUNT> --rate <USD_INR_RATE>

# Manage verified skills
freelance skill-add --domain "<DOMAIN>" --name "<NAME>" --description "<DESC>" --proof-url "<URL>"
freelance skill-delete --id "<ID>"
freelance skill-list

# List pipeline leads
freelance lead-list

# Run BM25 & Graph alignment audit
freelance audit --query "<TECH_STACK_OR_BRIEF>"

# Launch pure analytics web dashboard
freelance serve --port 3000
```
