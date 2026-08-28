use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "freelance",
    author = "Gaurav Wankhede",
    version = "0.1.0",
    about = "Graph-Powered Freelance Opportunity Intelligence Engine with BM25 Search, Turso Cloud DB, Indian Tax Compliance & Topcoat Web UI"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Start the Topcoat full-stack web dashboard for visual analytics and telemetry
    Serve(ServeArgs),

    /// Ingest a job link or text brief, auto-fill database, and generate Founder Playbook pitch copy
    Ingest(IngestArgs),

    /// Generate or view the Founder Playbook outreach copy for a specific lead ID
    Pitch(PitchArgs),

    /// Add a new global client opportunity lead manually
    LeadAdd(LeadAddArgs),

    /// List all tracked client leads with alignment scores
    LeadList(LeadListArgs),

    /// Add a verified skill and proof URL to the database
    SkillAdd(SkillAddArgs),

    /// Delete a verified skill by ID from the database
    SkillDelete(SkillDeleteArgs),

    /// List all verified skills in the database
    SkillList,

    /// Perform a BM25 + Graph alignment audit against a job description or skill query
    Audit(AuditArgs),

    /// Calculate Indian Income Tax (Section 44ADA Presumptive Taxation + GST LUT rules)
    Tax(TaxArgs),

    /// Show financial telemetry, AI harness subscription costs, and net INR margin
    Finance(FinanceArgs),
}

#[derive(Args, Debug)]
pub struct ServeArgs {
    #[arg(short, long, default_value_t = 3000)]
    pub port: u16,
}

#[derive(Args, Debug)]
pub struct IngestArgs {
    #[arg(short, long)]
    pub input: String,

    #[arg(short, long, default_value = "Auto")]
    pub platform: String,
}

#[derive(Args, Debug)]
pub struct PitchArgs {
    #[arg(short, long)]
    pub lead_id: String,
}

#[derive(Args, Debug)]
pub struct LeadAddArgs {
    #[arg(short, long)]
    pub platform: String,

    #[arg(short, long)]
    pub client: String,

    #[arg(short, long)]
    pub title: String,

    #[arg(short, long)]
    pub rate: f64,

    #[arg(long, default_value = "hourly")]
    pub rate_type: String,

    #[arg(long, default_value_t = 4.0)]
    pub timezone_overlap: f64,

    #[arg(short, long, value_delimiter = ',')]
    pub stack: Vec<String>,

    #[arg(short, long, default_value = "")]
    pub notes: String,
}

#[derive(Args, Debug)]
pub struct LeadListArgs {
    #[arg(short, long)]
    pub status: Option<String>,
}

#[derive(Args, Debug)]
pub struct SkillAddArgs {
    #[arg(short, long)]
    pub domain: String,

    #[arg(short, long)]
    pub name: String,

    #[arg(short, long)]
    pub description: String,

    #[arg(short, long, default_value_t = 0.95)]
    pub weight: f64,

    #[arg(short, long, default_value = "https://github.com/Gaurav-Wankhede/audio-engineering")]
    pub proof_url: String,
}

#[derive(Args, Debug)]
pub struct SkillDeleteArgs {
    #[arg(short, long)]
    pub id: String,
}

#[derive(Args, Debug)]
pub struct AuditArgs {
    #[arg(short, long)]
    pub query: String,
}

#[derive(Args, Debug)]
pub struct TaxArgs {
    #[arg(short, long, default_value_t = 60000.0)]
    pub gross_usd: f64,

    #[arg(short, long, default_value_t = 86.5)]
    pub rate: f64,
}

#[derive(Args, Debug)]
pub struct FinanceArgs {
    #[arg(short, long, default_value_t = 86.5)]
    pub usd_inr_rate: f64,

    #[arg(long, default_value_t = 250.0)]
    pub ai_tools_expense_usd: f64,

    #[arg(short, long, default_value_t = 9600.0)]
    pub monthly_gross_usd: f64,
}
