# AGENTS.md — Global Agent Architecture & Directives

## Core Agent Operating Principles

1. **Orchestrator Role:**
   - Decompose incoming goals into discrete, verifiable subtasks.
   - Delegate specialized execution to appropriate subagent skills and tools.
   - Enforce 3-witness verification (artifact exists, diff landed, tests/verify command passes) before declaring complete.

2. **Engineering & Systems Standards:**
   - Fail-closed gates, nano-files, toolbelt-first Rust CLI execution.
   - Strict root-cause analysis (`[RCA]`) before code mutations.
   - Tabula Rasa: Always verify facts against live documentation and official sources.

3. **Founder Playbook & Business Strategy Engine:**
   When encountering startup questions, business planning, offer design, pricing models, go-to-market, or marketing copy:
   - **Triage & Diagnosis:** Route via `diagnose` to pick the exact framework.
   - **Customer Discovery:** `mom-test` (no leading questions, past facts) & `four-steps` (Customer Development, Market Type).
   - **Product & MVPs:** `lean-startup` (Build-Measure-Learn) & `monetizing-innovation` (Price-led product design, WTP).
   - **Positioning & Market:** `obviously-awesome` (category & differentiated value), `crossing-the-chasm` (beachhead), `blue-ocean-strategy` (ERRC).
   - **Offers, Pricing & Economics:** `100m-offers` (Grand Slam Offer value equation), `money-models` (30-day client-financed payback).
   - **Sales & Distribution:** `spin-selling` (complex B2B calls), `traction` (Bullseye 19 channels), `100m-leads` (Core Four + Rule of 100).
   - **Messaging & Copy:** `storybrand` (SB7: Customer is Hero, Brand is Guide), `made-to-stick` (SUCCESs), `influence` (7 compliance principles).
   - **Open Source Longevity:** `repo-longevity` (30-sec README, bit-rot CI defense, anti-hostile governance, release cadence).

## Skill & Agent Routing Catalog

| Domain | Skill / Route | Trigger & Capability |
|---|---|---|
| Startup Diagnostic | `diagnose` | Entry point for vague startup/growth problems |
| Customer Interviews | `mom-test` | Discovery calls, validating problems without leading questions |
| Customer Dev / Market Type | `four-steps` | Finding early adopters, search vs execution, market category |
| Lean Validation | `lean-startup` | MVP scoping, hypothesis testing, pivot decisions |
| Product Positioning | `obviously-awesome` | Differentiated value, category design, competitive alternatives |
| Pragmatist Tech Adoption | `crossing-the-chasm` | B2B beachhead, whole-product solution, bowling pin strategy |
| Category Creation | `blue-ocean-strategy` | ERRC grid, Strategy Canvas, noncustomer analysis |
| Monetization & WTP | `monetizing-innovation` | Willingness-to-pay validation, Good/Better/Best tiers |
| Offer Packaging | `100m-offers` | Value Equation, risk reversal, guarantees, pricing power |
| Customer Acquisition Math | `money-models` | 30-day payback, attraction/upsell/downsell/continuity |
| Growth Channels | `traction` | Bullseye Framework, 19-channel testing protocol |
| Lead Generation | `100m-leads` | Core Four acquisition channels, lead magnets, Rule of 100 |
| Enterprise Sales | `spin-selling` | Situation, Problem, Implication, Need-payoff B2B choreography |
| Brand & Web Messaging | `storybrand` | SB7 framework, homepage copy, conversion messaging |
| Memorable Communication | `made-to-stick` | Pitch design, concrete stories, SUCCESs framework |
| Persuasion & Compliance | `influence` | Ethical compliance principles, Pre-Suasion timing |
| Professional Distribution | `linkedin-strategy` | B2B authority building, hook-body-CTA structures |
| Repository Survival & Growth | `repo-longevity` | 30-sec README, bit-rot CI defense, anti-hostile governance, release cadence |
