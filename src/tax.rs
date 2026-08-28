use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayComparison {
    pub channel_name: String,
    pub platform_fee_percent: f64,
    pub fx_spread_percent: f64,
    pub estimated_gross_realized_usd: f64,
    pub estimated_realized_inr: f64,
    pub fee_loss_inr: f64,
    pub fira_automation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndianTaxReport {
    pub gross_annual_usd: f64,
    pub mid_market_rate: f64,
    pub sbi_tt_buying_rate: f64,
    pub gross_annual_inr_rule_115: f64,
    pub gross_annual_inr_realized: f64,
    pub is_eligible_44ada: bool,
    pub deemed_taxable_profit_inr: f64,
    pub deemed_tax_free_expenses_inr: f64,
    pub base_income_tax_inr: f64,
    pub section_87a_rebate_inr: f64,
    pub net_tax_before_cess_inr: f64,
    pub health_and_education_cess_inr: f64,
    pub total_tax_payable_inr: f64,
    pub effective_tax_rate_on_gross_percent: f64,
    pub net_annual_post_tax_inr: f64,
    pub net_annual_post_tax_usd: f64,
    pub net_monthly_post_tax_inr: f64,
    pub fema_purpose_code: String,
    pub gst_status: String,
    pub gst_lut_applicable: bool,
    pub advance_tax_due_date: String,
    pub gateway_options: Vec<GatewayComparison>,
    pub statutory_conversion_notes: Vec<String>,
}

pub struct IndianTaxEngine;

impl IndianTaxEngine {
    /// Computes full Indian Tax and Forex Currency Conversion liability
    /// in accordance with Rule 115 (SBI TT Buying Rate), Section 44ADA Presumptive Taxation,
    /// Section 115BAC New Tax Regime, and FEMA Foreign Exchange Inward Remittance laws.
    /// Handles zero revenue ($0 USD), negative clamps, and extreme bounds deterministically.
    pub fn compute_tax(gross_annual_usd_raw: f64, mid_market_rate_raw: f64) -> IndianTaxReport {
        let gross_annual_usd = gross_annual_usd_raw.max(0.0);
        let mid_market_rate = mid_market_rate_raw.max(1.0);

        // Statutory Rule 115: Uses SBI TT Buying Rate (typically ~0.35 INR below mid-market)
        let sbi_tt_buying_rate = (mid_market_rate - 0.35).max(1.0);
        let gross_annual_inr_rule_115 = gross_annual_usd * sbi_tt_buying_rate;
        let gross_annual_inr_realized = (gross_annual_usd * (sbi_tt_buying_rate - 0.40)).max(0.0);

        // Section 44ADA: Limit is Rs 75 Lakhs (Rs 7,500,000) for 100% digital foreign receipts
        let max_44ada_limit_inr = 7_500_000.0;
        let is_eligible_44ada = gross_annual_inr_rule_115 <= max_44ada_limit_inr;

        // Under 44ADA, only 50% of gross receipts is deemed taxable profit
        let (deemed_taxable_profit_inr, deemed_tax_free_expenses_inr) = if is_eligible_44ada {
            (gross_annual_inr_rule_115 * 0.50, gross_annual_inr_rule_115 * 0.50)
        } else {
            (gross_annual_inr_rule_115 * 0.70, gross_annual_inr_rule_115 * 0.30)
        };

        // Compute Tax under New Tax Regime Slabs (FY 2024-25 / FY 2025-26 Section 115BAC)
        let taxable = deemed_taxable_profit_inr;
        let mut base_tax = 0.0;

        if taxable > 2_400_000.0 {
            base_tax += (taxable - 2_400_000.0) * 0.30;
            base_tax += 400_000.0 * 0.25; // 20L to 24L
            base_tax += 400_000.0 * 0.20; // 16L to 20L
            base_tax += 400_000.0 * 0.15; // 12L to 16L
            base_tax += 400_000.0 * 0.10; // 8L to 12L
            base_tax += 400_000.0 * 0.05; // 4L to 8L
        } else if taxable > 2_000_000.0 {
            base_tax += (taxable - 2_000_000.0) * 0.25;
            base_tax += 400_000.0 * 0.20;
            base_tax += 400_000.0 * 0.15;
            base_tax += 400_000.0 * 0.10;
            base_tax += 400_000.0 * 0.05;
        } else if taxable > 1_600_000.0 {
            base_tax += (taxable - 1_600_000.0) * 0.20;
            base_tax += 400_000.0 * 0.15;
            base_tax += 400_000.0 * 0.10;
            base_tax += 400_000.0 * 0.05;
        } else if taxable > 1_200_000.0 {
            base_tax += (taxable - 1_200_000.0) * 0.15;
            base_tax += 400_000.0 * 0.10;
            base_tax += 400_000.0 * 0.05;
        } else if taxable > 800_000.0 {
            base_tax += (taxable - 800_000.0) * 0.10;
            base_tax += 400_000.0 * 0.05;
        } else if taxable > 400_000.0 {
            base_tax += (taxable - 400_000.0) * 0.05;
        }

        // Section 87A Rebate: Under New Tax Regime, if taxable profit <= 7,00,000, rebate = 100%
        let section_87a_rebate_inr = if taxable <= 700_000.0 && taxable > 0.0 {
            base_tax
        } else {
            0.0
        };

        let net_tax_before_cess_inr = (base_tax - section_87a_rebate_inr).max(0.0);
        let health_and_education_cess_inr = net_tax_before_cess_inr * 0.04;
        let total_tax_payable_inr = net_tax_before_cess_inr + health_and_education_cess_inr;

        let effective_tax_rate_on_gross_percent = if gross_annual_inr_rule_115 > 0.0 {
            (total_tax_payable_inr / gross_annual_inr_rule_115) * 100.0
        } else {
            0.0
        };

        let net_annual_post_tax_inr = (gross_annual_inr_realized - total_tax_payable_inr).max(0.0);
        let net_annual_post_tax_usd = if mid_market_rate > 0.0 { net_annual_post_tax_inr / mid_market_rate } else { 0.0 };
        let net_monthly_post_tax_inr = net_annual_post_tax_inr / 12.0;

        // GST Rules for Export of Services
        let (gst_status, gst_lut_applicable) = if gross_annual_inr_rule_115 > 2_000_000.0 {
            (
                "Mandatory GST Registration (Turnover > Rs 20 Lakhs). Zero-rated supply under Section 16 IGST Act.".to_string(),
                true,
            )
        } else if gross_annual_inr_rule_115 > 0.0 {
            (
                "Optional GST Registration (Turnover <= Rs 20 Lakhs). If registered, file LUT for 0% IGST export.".to_string(),
                true,
            )
        } else {
            (
                "Zero Turnover ($0.00). No GST registration or Advance Tax liability required.".to_string(),
                false,
            )
        };

        let advance_tax_due_date = if gross_annual_usd <= 0.0 {
            "No Advance Tax liability ($0 Turnover)".to_string()
        } else if is_eligible_44ada {
            "Single Installment: 100% payable on or before March 15 (Section 211)".to_string()
        } else {
            "Quarterly Installments: June 15 (15%), Sept 15 (45%), Dec 15 (75%), March 15 (100%)".to_string()
        };

        // Gateway Friction & Realization Comparison
        let gateway_options = vec![
            GatewayComparison {
                channel_name: "Direct Bank Wire / Wise Business / Skydo".to_string(),
                platform_fee_percent: 0.0,
                fx_spread_percent: 0.5,
                estimated_gross_realized_usd: gross_annual_usd * 0.995,
                estimated_realized_inr: (gross_annual_usd * 0.995 * (mid_market_rate - 0.15)).max(0.0),
                fee_loss_inr: (gross_annual_usd * 0.005 * mid_market_rate).max(0.0),
                fira_automation: "Automated FIRA / e-FIRC provided directly for EDPMS".to_string(),
            },
            GatewayComparison {
                channel_name: "Contra / Freelancermap (Direct Client Inbound)".to_string(),
                platform_fee_percent: 0.0,
                fx_spread_percent: 1.0,
                estimated_gross_realized_usd: gross_annual_usd * 0.99,
                estimated_realized_inr: (gross_annual_usd * 0.99 * (mid_market_rate - 0.35)).max(0.0),
                fee_loss_inr: (gross_annual_usd * 0.01 * mid_market_rate).max(0.0),
                fira_automation: "Bank wire generates statutory FIRA via receiving bank".to_string(),
            },
            GatewayComparison {
                channel_name: "Upwork Freelance Platform".to_string(),
                platform_fee_percent: 10.0,
                fx_spread_percent: 1.5,
                estimated_gross_realized_usd: gross_annual_usd * 0.90,
                estimated_realized_inr: (gross_annual_usd * 0.90 * (mid_market_rate - 1.20)).max(0.0),
                fee_loss_inr: ((gross_annual_usd * mid_market_rate) - (gross_annual_usd * 0.90 * (mid_market_rate - 1.20))).max(0.0),
                fira_automation: "Manual FIRC request required through Upwork support bank".to_string(),
            },
            GatewayComparison {
                channel_name: "PayPal / Standard Stripe (Worst Friction)".to_string(),
                platform_fee_percent: 4.4,
                fx_spread_percent: 3.5,
                estimated_gross_realized_usd: gross_annual_usd * 0.956,
                estimated_realized_inr: (gross_annual_usd * 0.956 * (mid_market_rate - 2.80)).max(0.0),
                fee_loss_inr: ((gross_annual_usd * mid_market_rate) - (gross_annual_usd * 0.956 * (mid_market_rate - 2.80))).max(0.0),
                fira_automation: "Monthly consolidated FIRC downloadable from dashboard".to_string(),
            },
        ];

        let statutory_conversion_notes = vec![
            "Rule 115 Statutory Exchange Rate: Income Tax computation legally requires the State Bank of India (SBI) TT Buying Rate on the specified date (the last day of the month preceding receipt).".to_string(),
            "FEMA Purpose Code: Always declare Purpose Code 'P0802' (Software consultancy and implementation) or 'P0803' (Data processing/IT services) on your bank inward remittance forms.".to_string(),
            "Foreign Inward Remittance Advice (FIRA): Retain bank FIRA certificates for every transfer to prove receipt in convertible foreign exchange for 0% GST zero-rated export audits.".to_string(),
            "Section 43AA Forex Difference: The variance between statutory Rule 115 SBI TTBR conversion and actual bank realization amount is accounted as foreign exchange fluctuation profit/loss.".to_string(),
            "Bank GST on Conversion: The 18% GST levied by Indian banks on currency conversion and wire processing charges is eligible for Input Tax Credit (ITC) if you are GST registered.".to_string(),
        ];

        IndianTaxReport {
            gross_annual_usd,
            mid_market_rate,
            sbi_tt_buying_rate,
            gross_annual_inr_rule_115,
            gross_annual_inr_realized,
            is_eligible_44ada,
            deemed_taxable_profit_inr,
            deemed_tax_free_expenses_inr,
            base_income_tax_inr: base_tax,
            section_87a_rebate_inr,
            net_tax_before_cess_inr,
            health_and_education_cess_inr,
            total_tax_payable_inr,
            effective_tax_rate_on_gross_percent,
            net_annual_post_tax_inr,
            net_annual_post_tax_usd,
            net_monthly_post_tax_inr,
            fema_purpose_code: "P0802 (Software Consultancy) / P0803 (IT Services)".to_string(),
            gst_status,
            gst_lut_applicable,
            advance_tax_due_date,
            gateway_options,
            statutory_conversion_notes,
        }
    }
}
