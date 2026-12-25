use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub root_path: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateWorkspaceInput {
    pub name: String,
    pub root_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub compact_summary: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateProjectInput {
    pub workspace_id: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateProjectInput {
    pub name: Option<String>,
    pub description: Option<String>,
    pub compact_summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandKit {
    pub id: String,
    pub project_id: String,
    pub colors_json: String,
    pub typography_json: String,
    pub radii_json: String,
    pub motion_rules_json: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectHistoryEntry {
    pub id: String,
    pub project_id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub action: String,
    pub diff_json: String,
    pub actor: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub app: String,
    pub version: String,
    pub bind_addr: String,
    pub uptime_secs: u64,
    pub db_ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveMetricsSnapshot {
    pub timestamp: String,
    pub uptime_secs: u64,
    pub cpu_global_pct: f32,
    pub ram_total_mb: u64,
    pub ram_used_mb: u64,
    pub ram_available_mb: u64,
    pub process_ram_mb: u64,
    pub process_cpu_pct: f32,
    pub active_processes: usize,
    pub api_requests: u64,
    pub api_errors: u64,
    pub avg_api_latency_ms: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RenderProfile {
    Draft,
    Preview,
    Production,
    HighQuality,
}

impl RenderProfile {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Preview => "preview",
            Self::Production => "production",
            Self::HighQuality => "high_quality",
        }
    }

    pub fn parse_str(value: &str) -> Self {
        match value {
            "preview" => Self::Preview,
            "production" => Self::Production,
            "high_quality" => Self::HighQuality,
            _ => Self::Draft,
        }
    }

    pub fn scale(&self) -> f32 {
        match self {
            Self::Draft => 0.5,
            Self::Preview => 0.75,
            Self::Production | Self::HighQuality => 1.0,
        }
    }

    pub fn crf(&self) -> &'static str {
        match self {
            Self::Draft => "28",
            Self::Preview => "23",
            Self::Production => "18",
            Self::HighQuality => "14",
        }
    }

    pub fn preset(&self) -> &'static str {
        match self {
            Self::Draft => "ultrafast",
            Self::Preview => "veryfast",
            Self::Production => "medium",
            Self::HighQuality => "slow",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Video {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub fps: i64,
    pub width: i64,
    pub height: i64,
    pub compact_summary: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateVideoInput {
    pub title: String,
    pub fps: Option<i64>,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    pub id: String,
    pub video_id: String,
    pub order_index: i64,
    pub name: String,
    pub template_id: String,
    pub duration_frames: i64,
    pub config_json: String,
    pub content_hash: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateSceneInput {
    pub name: String,
    pub template_id: String,
    pub duration_frames: Option<i64>,
    pub config_json: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSceneInput {
    pub name: Option<String>,
    pub duration_frames: Option<i64>,
    pub order_index: Option<i64>,
    pub config_json: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoVersion {
    pub id: String,
    pub video_id: String,
    pub version_number: i64,
    pub snapshot_json: String,
    pub snapshot_hash: String,
    pub created_by: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StartRenderInput {
    pub profile: Option<RenderProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderJob {
    pub id: String,
    pub workspace_id: String,
    pub project_id: String,
    pub video_id: String,
    pub version_id: String,
    pub kind: String,
    pub profile: String,
    pub status: String,
    pub progress_pct: i64,
    pub error_text: Option<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderArtifact {
    pub id: String,
    pub job_id: String,
    pub version_id: String,
    pub profile: String,
    pub output_path: String,
    pub size_bytes: i64,
    pub duration_ms: i64,
    pub avg_fps: f64,
    pub peak_ram_mb: i64,
    pub sha256: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtractedBrandTokens {
    pub colors: Vec<String>,
    pub fonts: Vec<String>,
    pub radii: Vec<String>,
    pub css_vars: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredComponent {
    pub name: String,
    pub file_path: String,
    pub category: String,
    pub props: Vec<String>,
    pub jsx_tags: Vec<String>,
    pub imports: Vec<String>,
    pub has_tailwind_classes: bool,
    pub line_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalProjectScan {
    pub local_path: String,
    pub framework: String,
    pub dependencies: Vec<String>,
    pub component_count: usize,
    pub components: Vec<DiscoveredComponent>,
    pub brand_tokens: ExtractedBrandTokens,
    pub tree_fingerprint: String,
    pub scanned_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarityBreakdown {
    pub jsx_structure: u8,
    pub props_overlap: u8,
    pub category_match: u8,
    pub styling_match: u8,
    pub imports_overlap: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentSimilarityReport {
    pub component_a: String,
    pub component_b: String,
    pub score: u8,
    pub decision: String,
    pub breakdown: SimilarityBreakdown,
    pub shared_props: Vec<String>,
    pub suggested_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedComponentRecord {
    pub id: String,
    pub name: String,
    pub version: String,
    pub category: String,
    pub props_schema_json: String,
    pub dependencies_json: String,
    pub confidence_score: i64,
    pub source_projects_json: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentAdapterRecord {
    pub id: String,
    pub component_id: String,
    pub project_id: String,
    pub adapter_path: String,
    pub token_mapping_json: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConnectExternalProjectInput {
    pub local_path: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CompareProjectsInput {
    pub project_a_path: String,
    pub project_b_path: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegisterSharedComponentInput {
    pub name: String,
    pub category: String,
    pub props: Vec<String>,
    pub dependencies: Vec<String>,
    pub confidence_score: i64,
    pub source_projects: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricHistoryPoint {
    pub ts: String,
    pub cpu_pct: f32,
    pub ram_mb: u64,
    pub process_ram_mb: u64,
    pub api_latency_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderComparisonReport {
    pub baseline_render_id: String,
    pub candidate_render_id: String,
    pub duration_delta_ms: i64,
    pub duration_delta_pct: f64,
    pub size_delta_bytes: i64,
    pub size_delta_pct: f64,
    pub ram_delta_mb: i64,
    pub ram_delta_pct: f64,
    pub regression_detected: bool,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationRecommendation {
    pub id: String,
    pub project_id: String,
    pub video_id: String,
    pub severity: String,
    pub problem: String,
    pub evidence_json: String,
    pub probable_cause: String,
    pub proposed_solution: String,
    pub estimated_gain: String,
    pub regression_risk: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoComparisonPayload {
    pub comparison: RenderComparisonReport,
    pub recommendations: Vec<OptimizationRecommendation>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TtsMode {
    Local,
    External,
}

impl TtsMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::External => "external",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtsVoice {
    pub id: String,
    pub name: String,
    pub lang: String,
    pub gender: String,
    pub provider: String,
    pub mode: TtsMode,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SynthesizeTtsInput {
    pub text: String,
    pub lang: Option<String>,
    pub voice: Option<String>,
    pub rate: Option<String>,
    pub mode: Option<TtsMode>,
    pub provider: Option<String>,
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynthesizeTtsOutput {
    pub id: String,
    pub filename: String,
    pub output_path: String,
    pub url: String,
    pub size_bytes: i64,
    pub mode: String,
    pub provider: String,
    pub voice: String,
}
