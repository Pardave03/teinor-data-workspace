
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoginResponse {
    pub authenticated: bool,
    pub email: String,
    pub name: String,
    pub role: String,
    pub message: String,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub database: String,
    pub db_connected: bool,
    pub db_path: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UploadCsvResponse {
    pub schema_name: String,
    pub table_name: String,
    pub mode: String,
    pub rows_inserted: usize,
    pub total_rows: i64,
    pub columns: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatabaseTreeResponse {
    pub schemas: BTreeMap<String, Vec<String>>,
}

impl DatabaseTreeResponse {
    pub fn tables_for(&self, schema: &str) -> &[String] {
        self.schemas.get(schema).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn all_qualified(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for schema in ["bronze", "silver", "gold"] {
            for tbl in self.tables_for(schema) {
                out.push((schema.to_string(), tbl.clone()));
            }
        }
        out
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    #[serde(rename = "type")]
    pub col_type: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableDetailResponse {
    pub schema_name: String,
    pub table_name: String,
    pub row_count: i64,
    pub columns: Vec<ColumnInfo>,
    pub preview: Vec<Vec<Value>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueryExecuteRequest {
    pub sql: String,
    pub limit: Option<usize>,
    pub schema_context: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueryExecuteResponse {
    pub id: i64,
    pub query_text: String,
    #[serde(default)]
    pub database: String,
    #[serde(default)]
    pub schema_context: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub row_count: usize,
    pub duration_ms: f64,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExplainStep {
    pub id: i64,
    pub parent: i64,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueryExplainResponse {
    pub query_text: String,
    pub steps: Vec<ExplainStep>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueryHistoryItem {
    pub id: i64,
    pub query_text: String,
    pub status: String,
    pub duration_ms: f64,
    pub rows_returned: i64,
    pub error_message: Option<String>,
    pub executed_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueryHistoryResponse {
    pub items: Vec<QueryHistoryItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LabelValueItem {
    pub label: String,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DashboardSummaryResponse {
    pub total_tables: usize,
    pub total_records: i64,
    pub analyzed_table: Option<String>,
    pub total_sales: Option<f64>,
    pub total_revenue: Option<f64>,
    pub sales_by_date: Vec<LabelValueItem>,
    pub sales_by_category: Vec<LabelValueItem>,
    pub top_products: Vec<LabelValueItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub detail: String,
}

// --- Snowflake Pillars (SQLite-persisted backend records) ---

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActivityRecord {
    pub id: i64,
    pub actor: String,
    pub action: String,
    pub resource: String,
    pub details: String,
    pub created_at: String,
}


#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedQueryRecord {
    pub id: i64,
    pub name: String,
    pub folder: String,
    pub description: String,
    pub sql: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImportHistoryItem {
    pub id: i64,
    pub file_name: String,
    pub schema_name: String,
    pub table_name: String,
    pub rows_inserted: i64,
    pub mode: String,
    pub status: String,
    pub role_used: String,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub schema_name: String,
    pub table_name: String,
    pub row_count: i64,
    pub description: String,
    pub owner: String,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PipelineItem {
    pub id: i64,
    pub name: String,
    pub source_schema: String,
    pub source_table: String,
    pub target_schema: String,
    pub target_table: String,
    pub sql_query: String,
    pub target_lag: String,
    pub status: String,
    pub last_run_at: Option<String>,
    pub last_row_count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PipelineRunResult {
    pub run_id: i64,
    pub pipeline_id: i64,
    pub pipeline_name: String,
    pub target_schema: String,
    pub target_table: String,
    pub rows_produced: i64,
    pub duration_ms: f64,
    pub status: String,
    pub executed_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LineageEdge {
    pub pipeline_id: i64,
    pub pipeline_name: String,
    pub source: String,
    pub target: String,
    pub status: String,
    pub last_row_count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableSnapshotItem {
    pub id: i64,
    pub version: i64,
    pub schema_name: String,
    pub table_name: String,
    pub row_count: i64,
    pub note: String,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CloneTableResponse {
    pub source: String,
    pub target: String,
    pub row_count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreateTableResponse {
    pub schema_name: String,
    pub table_name: String,
    pub columns: Vec<ColumnInfo>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SemanticViewItem {
    pub id: i64,
    pub name: String,
    pub base_table: String,
    pub description: String,
    pub dimensions: Vec<String>,
    pub metrics: Vec<String>,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentRecord {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub model: String,
    pub system_prompt: String,
    pub semantic_view: String,
    pub tools: Vec<String>,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentAskResponse {
    pub agent_name: String,
    pub role_used: String,
    pub answer: String,
    pub executed_sql: String,
    pub tools_used: Vec<String>,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub duration_ms: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct McpToolRecord {
    pub name: String,
    pub category: String,
    pub description: String,
    pub input_schema: String,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MlModelRecord {
    pub id: i64,
    pub name: String,
    pub task: String,
    pub framework: String,
    pub target_table: String,
    pub target_column: String,
    pub schema_name: String,
    pub metric: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MlPredictionRow {
    pub label: String,
    pub observed: f64,
    pub score: f64,
    pub flag: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MlPredictResponse {
    pub model_name: String,
    pub task: String,
    pub table_analyzed: String,
    pub column_analyzed: String,
    pub summary: String,
    pub mean: f64,
    pub std_dev: f64,
    pub predictions: Vec<MlPredictionRow>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RbacRoleRecord {
    pub name: String,
    pub description: String,
    pub can_upload: bool,
    pub can_run_pipelines: bool,
    pub can_execute_sql: bool,
    pub can_manage_governance: bool,
    pub mask_sensitive: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AutomationRecord {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub schedule: String,
    pub description: String,
    pub enabled: bool,
    pub last_run_at: Option<String>,
    pub last_result: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AutomationRunResponse {
    pub id: i64,
    pub name: String,
    pub status: String,
    pub summary: String,
    pub details: Vec<String>,
    pub executed_at: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavSection {
    Home,
    Search,
    Worksheets,
    Upload,
    Databases,
    Dashboards,
    Diagram,
    History,
    Activity,
    Pipelines,
    Bronze,
    Silver,
    Gold,
    SavedQueries,
    AgentStudio,
    SemanticViews,
    McpTools,
    MlModels,
    Automations,
    Catalog,
    Governance,
    Settings,
}

impl NavSection {
    pub fn meta(self) -> (&'static str, &'static str) {
        match self {
            NavSection::Home => ("Workspace", "Home"),
            NavSection::Search => ("Workspace", "Universal Search"),
            NavSection::Worksheets => ("Workspace", "Worksheets"),
            NavSection::Upload => ("Ingestion", "Add data & Copy History"),
            NavSection::Databases => ("Horizon Catalog", "Databases"),
            NavSection::Dashboards => ("Workspace", "Dashboards"),
            NavSection::Diagram => ("Workspace", "Diagrama de Flujo"),
            NavSection::History => ("Monitoring", "Query History"),
            NavSection::Activity => ("Monitoring", "Activity"),
            NavSection::Pipelines => ("Transformation", "Dynamic Tables & Lineage"),
            NavSection::Bronze => ("Transformation", "Bronze (Raw)"),
            NavSection::Silver => ("Transformation", "Silver (Clean)"),
            NavSection::Gold => ("Transformation", "Gold (Analytics)"),
            NavSection::SavedQueries => ("Workspace", "Saved Queries"),
            NavSection::AgentStudio => ("AI · Cortex", "Agent Studio"),
            NavSection::SemanticViews => ("AI · Cortex", "Semantic Views"),
            NavSection::McpTools => ("AI · Cortex", "MCP & tools"),
            NavSection::MlModels => ("Machine Learning", "Model Registry & Scoring"),
            NavSection::Automations => ("Monitoring", "Automations"),
            NavSection::Catalog => ("Horizon Catalog", "Data Catalog & Metadata"),
            NavSection::Governance => ("Horizon Catalog", "Governance & RBAC"),
            NavSection::Settings => ("Admin", "Settings"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum WorkTab {
    Sql {
        id: String,
        title: String,
        sql: String,
        schema_context: String,
    },
    Table {
        id: String,
        title: String,
        schema: String,
        table: String,
    },
}

impl WorkTab {
    pub fn id(&self) -> &str {
        match self {
            WorkTab::Sql { id, .. } | WorkTab::Table { id, .. } => id,
        }
    }

    pub fn title(&self) -> &str {
        match self {
            WorkTab::Sql { title, .. } | WorkTab::Table { title, .. } => title,
        }
    }
}

pub fn json_cell_to_string(v: &Value) -> String {
    match v {
        Value::Null => "NULL".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

pub fn format_number_compact(val: f64) -> String {
    if val.fract().abs() < 0.005 {
        format!("{:.0}", val)
    } else {
        format!("{:.2}", val)
    }
}

pub fn parse_csv_preview(text: &str, max_rows: usize) -> (Vec<String>, Vec<Vec<String>>) {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let Some(header_line) = lines.next() else {
        return (Vec::new(), Vec::new());
    };
    let split_line = |line: &str| -> Vec<String> {
        line.split(',')
            .map(|c| c.trim().trim_matches('"').to_string())
            .collect()
    };
    let cols = split_line(header_line);
    let rows = lines.take(max_rows).map(split_line).collect();
    (cols, rows)
}


#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PasswordResetRequestResponse {
    pub sent: bool,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PasswordResetCodeResponse {
    pub verified: bool,
    pub reset_token: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PasswordResetConfirmResponse {
    pub updated: bool,
    pub message: String,
}
