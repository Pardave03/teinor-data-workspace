use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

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

    pub fn total_tables(&self) -> usize {
        ["bronze", "silver", "gold"]
            .iter()
            .map(|s| self.tables_for(s).len())
            .sum()
    }

    pub fn find_schema_of(&self, table_name: &str) -> Option<&'static str> {
        let needle = table_name.trim().to_lowercase();
        for schema in ["bronze", "silver", "gold"] {
            if self
                .tables_for(schema)
                .iter()
                .any(|t| t.to_lowercase() == needle)
            {
                return Some(schema);
            }
        }
        None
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
    pub limit: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueryExecuteResponse {
    pub id: i64,
    pub query_text: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub row_count: usize,
    pub duration_ms: f64,
    pub status: String,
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreateTableResponse {
    pub schema_name: String,
    pub table_name: String,
    pub columns: Vec<ColumnInfo>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub schema_name: String,
    pub table_name: String,
    pub row_count: i64,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedQueryRecord {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub description: String,
    pub sql: String,
    #[serde(default)]
    pub updated_at: String,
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
pub struct UploadHistoryItem {
    pub id: i64,
    pub file_name: String,
    pub schema_name: String,
    pub table_name: String,
    #[serde(default)]
    pub rows_inserted: Option<i64>,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub error_message: Option<String>,
    #[serde(default)]
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceRecord {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceListResponse {
    pub items: Vec<WorkspaceRecord>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFileSummary {
    pub id: i64,
    pub workspace_id: i64,
    #[serde(default)]
    pub folder_id: Option<i64>,
    pub name: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFileListResponse {
    pub items: Vec<WorkspaceFileSummary>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFileRecord {
    pub id: i64,
    pub workspace_id: i64,
    #[serde(default)]
    pub folder_id: Option<i64>,
    pub name: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFolderRecord {
    pub id: i64,
    pub workspace_id: i64,
    #[serde(default)]
    pub parent_folder_id: Option<i64>,
    pub name: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFolderListResponse {
    pub items: Vec<WorkspaceFolderRecord>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum EditorSaveOutcome {
    Saved(WorkspaceFileRecord),
    Conflict {
        message: String,
        current_updated_at: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFileLink {
    pub workspace_id: i64,
    #[serde(default)]
    pub workspace_name: String,
    #[serde(default)]
    pub folder_id: Option<i64>,
    pub file_id: i64,
    pub file_name: String,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

pub fn folder_breadcrumb_chain(
    folders: &[WorkspaceFolderRecord],
    folder_id: i64,
) -> Vec<WorkspaceFolderRecord> {
    let mut chain = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut current = Some(folder_id);
    while let Some(id) = current {
        if !seen.insert(id) {
            break;
        }
        if let Some(folder) = folders.iter().find(|f| f.id == id) {
            chain.push(folder.clone());
            current = folder.parent_folder_id;
        } else {
            break;
        }
    }
    chain.reverse();
    chain
}

pub fn folder_path_label(folders: &[WorkspaceFolderRecord], folder_id: Option<i64>) -> String {
    let Some(id) = folder_id else {
        return "Raíz".to_string();
    };
    let chain = folder_breadcrumb_chain(folders, id);
    if chain.is_empty() {
        format!("Carpeta #{id}")
    } else {
        chain
            .into_iter()
            .map(|f| f.name)
            .collect::<Vec<_>>()
            .join(" / ")
    }
}

pub fn folder_descendant_ids(
    folders: &[WorkspaceFolderRecord],
    root_folder_id: i64,
) -> std::collections::BTreeSet<i64> {
    let mut descendants = std::collections::BTreeSet::new();
    let mut stack = vec![root_folder_id];
    while let Some(pid) = stack.pop() {
        for f in folders {
            if f.parent_folder_id == Some(pid) && descendants.insert(f.id) {
                stack.push(f.id);
            }
        }
    }
    descendants
}

#[derive(Clone, Debug, PartialEq)]
pub struct FolderTreeItem {
    pub folder: WorkspaceFolderRecord,
    pub depth: usize,
    pub path_label: String,
}

pub fn flatten_folder_tree(folders: &[WorkspaceFolderRecord]) -> Vec<FolderTreeItem> {
    fn visit(
        folders: &[WorkspaceFolderRecord],
        parent_id: Option<i64>,
        depth: usize,
        prefix: &str,
        seen: &mut std::collections::BTreeSet<i64>,
        out: &mut Vec<FolderTreeItem>,
    ) {
        let mut children: Vec<&WorkspaceFolderRecord> = folders
            .iter()
            .filter(|f| f.parent_folder_id == parent_id)
            .collect();
        children.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
        for child in children {
            if !seen.insert(child.id) {
                continue;
            }
            let path_label = if prefix.is_empty() {
                child.name.clone()
            } else {
                format!("{prefix} / {}", child.name)
            };
            out.push(FolderTreeItem {
                folder: child.clone(),
                depth,
                path_label: path_label.clone(),
            });
            visit(folders, Some(child.id), depth + 1, &path_label, seen, out);
        }
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    visit(folders, None, 0, "", &mut seen, &mut out);
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavSection {
    Home,
    Workspaces,
    Worksheets,
    SavedQueries,
    Templates,
    Pipelines,
    Dashboards,
    Databases,
    Upload,
    History,
}

impl NavSection {
    pub fn meta(self) -> (&'static str, &'static str) {
        match self {
            NavSection::Home => ("Workspace", "Home"),
            NavSection::Workspaces => ("Projects", "Workspaces"),
            NavSection::Worksheets => ("Projects", "SQL Editor"),
            NavSection::SavedQueries => ("Projects", "Saved Queries"),
            NavSection::Templates => ("Projects", "Templates"),
            NavSection::Pipelines => ("Data", "Pipelines"),
            NavSection::Dashboards => ("Projects", "Dashboards"),
            NavSection::Databases => ("Data", "Databases"),
            NavSection::Upload => ("Data", "Upload data"),
            NavSection::History => ("Monitoring", "Query History"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplorerTab {
    Workspaces,
    Databases,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppTab {
    Home,
    Worksheet(String),
    Databases,
    Table(String, String),
    History,
    SavedQueries,
    Templates,
    Upload,
    Pipelines,
    Dashboards,
    Workspaces,
}

impl AppTab {
    pub fn key(&self) -> String {
        match self {
            AppTab::Home => "home".to_string(),
            AppTab::Worksheet(id) => format!("ws:{id}"),
            AppTab::Databases => "databases".to_string(),
            AppTab::Table(schema, table) => format!("tbl:{schema}.{table}"),
            AppTab::History => "history".to_string(),
            AppTab::SavedQueries => "saved".to_string(),
            AppTab::Templates => "templates".to_string(),
            AppTab::Upload => "upload".to_string(),
            AppTab::Pipelines => "pipes".to_string(),
            AppTab::Dashboards => "dash".to_string(),
            AppTab::Workspaces => "workspaces".to_string(),
        }
    }

    pub fn nav_section(&self) -> NavSection {
        match self {
            AppTab::Home => NavSection::Home,
            AppTab::Worksheet(_) => NavSection::Worksheets,
            AppTab::Databases | AppTab::Table(_, _) => NavSection::Databases,
            AppTab::History => NavSection::History,
            AppTab::SavedQueries => NavSection::SavedQueries,
            AppTab::Templates => NavSection::Templates,
            AppTab::Upload => NavSection::Upload,
            AppTab::Pipelines => NavSection::Pipelines,
            AppTab::Dashboards => NavSection::Dashboards,
            AppTab::Workspaces => NavSection::Workspaces,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorksheetTab {
    pub id: String,
    pub title: String,
    pub sql: String,
    #[serde(default)]
    pub workspace_link: Option<WorkspaceFileLink>,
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

pub fn is_json_null(v: &Value) -> bool {
    matches!(v, Value::Null)
}

pub fn json_as_f64(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }
}

pub fn format_number_compact(val: f64) -> String {
    let abs = val.abs();
    if abs >= 1_000_000.0 {
        format!("{:.2}M", val / 1_000_000.0)
    } else if abs >= 10_000.0 {
        format!("{:.1}K", val / 1_000.0)
    } else if val.fract().abs() < 0.005 {
        format!("{:.0}", val)
    } else {
        format!("{:.2}", val)
    }
}

pub fn format_int_commas(val: i64) -> String {
    let negative = val < 0;
    let digits = val.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if negative {
        out.push('-');
    }
    out.chars().rev().collect()
}

pub fn format_decimal_commas(val: f64) -> String {
    let negative = val < 0.0;
    let abs = val.abs();
    let int_part = abs.trunc() as i64;
    let frac = ((abs - abs.trunc()) * 100.0).round() as i64;
    let (adj_int, adj_frac) = if frac >= 100 {
        (int_part + 1, 0)
    } else {
        (int_part, frac)
    };
    let prefix = if negative { "-" } else { "" };
    format!("{prefix}{}.{:02}", format_int_commas(adj_int), adj_frac)
}

pub fn format_bytes(bytes: f64) -> String {
    if bytes < 1024.0 {
        format!("{:.0} B", bytes)
    } else if bytes < 1024.0 * 1024.0 {
        format!("{:.1} KB", bytes / 1024.0)
    } else {
        format!("{:.2} MB", bytes / (1024.0 * 1024.0))
    }
}

pub fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    current.push('"');
                    let _ = chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            ',' if !in_quotes => {
                fields.push(current.trim().to_string());
                current.clear();
            }
            '\r' => {}
            other => current.push(other),
        }
    }
    fields.push(current.trim().to_string());
    fields
}

pub fn parse_csv_preview(text: &str, max_rows: usize) -> (Vec<String>, Vec<Vec<String>>) {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let Some(header_line) = lines.next() else {
        return (Vec::new(), Vec::new());
    };
    let header_clean = header_line.trim_start_matches('\u{feff}');
    let cols = parse_csv_line(header_clean);
    let rows = lines.take(max_rows).map(parse_csv_line).collect();
    (cols, rows)
}

pub fn sanitize_table_name(filename: &str) -> String {
    let stem = filename
        .trim()
        .strip_suffix(".csv")
        .or_else(|| filename.trim().strip_suffix(".CSV"))
        .unwrap_or(filename.trim());

    let mut out = String::new();
    let mut prev_underscore = false;
    for ch in stem.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_underscore = false;
        } else if !prev_underscore && !out.is_empty() {
            out.push('_');
            prev_underscore = true;
        }
    }
    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed
        .chars()
        .next()
        .map(|c| c.is_ascii_digit())
        .unwrap_or(false)
    {
        format!("t_{trimmed}")
    } else {
        trimmed
    }
}

pub fn is_valid_identifier(name: &str) -> bool {
    let clean = name.trim();
    let mut chars = clean.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn csv_escape_field(raw: &str) -> String {
    if raw.contains(',') || raw.contains('"') || raw.contains('\n') || raw.contains('\r') {
        format!("\"{}\"", raw.replace('"', "\"\""))
    } else {
        raw.to_string()
    }
}

pub fn trigger_csv_download(
    filename: &str,
    columns: &[String],
    rows: &[Vec<Value>],
) -> Result<(), String> {
    let mut csv = String::new();
    csv.push_str(
        &columns
            .iter()
            .map(|c| csv_escape_field(c))
            .collect::<Vec<_>>()
            .join(","),
    );
    csv.push('\n');

    for row in rows {
        let line = row
            .iter()
            .map(|cell| {
                if is_json_null(cell) {
                    String::new()
                } else {
                    csv_escape_field(&json_cell_to_string(cell))
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        csv.push_str(&line);
        csv.push('\n');
    }

    let window = web_sys::window().ok_or_else(|| "Ventana no disponible".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "Documento no disponible".to_string())?;
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(&format!("\u{feff}{csv}")));
    let opts = BlobPropertyBag::new();
    opts.set_type("text/csv;charset=utf-8");
    let blob = Blob::new_with_str_sequence_and_options(&parts, &opts)
        .map_err(|_| "No se pudo generar el archivo CSV".to_string())?;
    let url = Url::create_object_url_with_blob(&blob)
        .map_err(|_| "No se pudo crear la URL de descarga".to_string())?;

    let el = document
        .create_element("a")
        .map_err(|_| "No se pudo crear el enlace de descarga".to_string())?;
    let anchor: HtmlAnchorElement = el
        .dyn_into()
        .map_err(|_| "Elemento de descarga inválido".to_string())?;
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();
    let _ = Url::revoke_object_url(&url);
    Ok(())
}

pub fn copy_text_to_clipboard(text: &str) {
    let owned = text.to_string();
    spawn_local(async move {
        let Some(window) = web_sys::window() else {
            return;
        };
        let navigator: JsValue = window.navigator().into();
        let Ok(clipboard) = js_sys::Reflect::get(&navigator, &JsValue::from_str("clipboard"))
        else {
            return;
        };
        if clipboard.is_undefined() || clipboard.is_null() {
            return;
        }
        let Ok(write_fn) = js_sys::Reflect::get(&clipboard, &JsValue::from_str("writeText")) else {
            return;
        };
        if let Ok(func) = write_fn.dyn_into::<js_sys::Function>() {
            if let Ok(ret) = func.call1(&clipboard, &JsValue::from_str(&owned)) {
                if let Ok(promise) = ret.dyn_into::<js_sys::Promise>() {
                    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                }
            }
        }
    });
}
