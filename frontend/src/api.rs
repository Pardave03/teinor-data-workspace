use gloo_net::http::Request;
use serde::Serialize;
use serde_json::json;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{File, FormData, Headers, RequestInit, RequestMode, Response};

use crate::models::{
    AgentAskResponse, AgentRecord, AutomationRecord, AutomationRunResponse, CatalogEntry,
    CloneTableResponse, ColumnInfo, CreateTableResponse, DashboardSummaryResponse,
    DatabaseTreeResponse, ErrorDetail, HealthResponse, ImportHistoryItem, LineageEdge,
    McpToolRecord, MlModelRecord, MlPredictResponse, PipelineItem, PipelineRunResult,
    QueryExecuteRequest, QueryExecuteResponse, QueryExplainResponse, QueryHistoryResponse,
    RbacRoleRecord, SavedQueryRecord, SemanticViewItem, TableDetailResponse, TableSnapshotItem,
    UploadCsvResponse,
};

pub const API_BASE: &str = match option_env!("TEINOR_API_BASE") {
    Some(value) => value,
    None => "http://127.0.0.1:8000/api",
};

async fn parse_json<T: serde::de::DeserializeOwned>(
    resp: gloo_net::http::Response,
) -> Result<T, String> {
    if resp.ok() {
        resp.json::<T>()
            .await
            .map_err(|e| format!("Error leyendo JSON: {e}"))
    } else if let Ok(err) = resp.json::<ErrorDetail>().await {
        Err(err.detail)
    } else {
        Err(format!("Error HTTP {}", resp.status()))
    }
}

async fn get_json<T: serde::de::DeserializeOwned>(path: &str, role: &str) -> Result<T, String> {
    let resp = Request::get(&format!("{API_BASE}{path}"))
        .header("X-Teinor-Role", role)
        .send()
        .await
        .map_err(|e| format!("Sin conexión con backend Rust: {e}"))?;
    parse_json(resp).await
}

async fn post_json<B: Serialize, T: serde::de::DeserializeOwned>(
    path: &str,
    body: &B,
    role: &str,
) -> Result<T, String> {
    let resp = Request::post(&format!("{API_BASE}{path}"))
        .header("X-Teinor-Role", role)
        .json(body)
        .map_err(|e| format!("Error serializando JSON: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Error de red: {e}"))?;
    parse_json(resp).await
}

async fn post_empty<T: serde::de::DeserializeOwned>(path: &str, role: &str) -> Result<T, String> {
    let resp = Request::post(&format!("{API_BASE}{path}"))
        .header("X-Teinor-Role", role)
        .send()
        .await
        .map_err(|e| format!("Error de red: {e}"))?;
    parse_json(resp).await
}

async fn put_json<B: Serialize, T: serde::de::DeserializeOwned>(
    path: &str,
    body: &B,
    role: &str,
) -> Result<T, String> {
    let resp = Request::put(&format!("{API_BASE}{path}"))
        .header("X-Teinor-Role", role)
        .json(body)
        .map_err(|e| format!("Error serializando JSON: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Error de red: {e}"))?;
    parse_json(resp).await
}

async fn delete_req(path: &str, role: &str) -> Result<(), String> {
    let resp = Request::delete(&format!("{API_BASE}{path}"))
        .header("X-Teinor-Role", role)
        .send()
        .await
        .map_err(|e| format!("Error eliminando: {e}"))?;
    if resp.ok() {
        Ok(())
    } else if let Ok(err) = resp.json::<ErrorDetail>().await {
        Err(err.detail)
    } else {
        Err(format!("Error HTTP {}", resp.status()))
    }
}

pub async fn get_health() -> Result<HealthResponse, String> {
    get_json("/health", "ACCOUNTADMIN").await
}

pub async fn get_database_tree() -> Result<DatabaseTreeResponse, String> {
    get_json("/databases/tree", "ACCOUNTADMIN").await
}

pub async fn get_table_details(schema: &str, table: &str) -> Result<TableDetailResponse, String> {
    get_json(&format!("/databases/tables/{schema}/{table}"), "ACCOUNTADMIN").await
}

pub async fn create_table(
    schema_name: &str,
    table_name: &str,
    description: &str,
    columns: Vec<ColumnInfo>,
    role: &str,
) -> Result<CreateTableResponse, String> {
    post_json(
        "/databases/tables",
        &json!({
            "schema_name": schema_name,
            "table_name": table_name,
            "description": description,
            "columns": columns
        }),
        role,
    )
    .await
}

pub async fn execute_query(
    sql: &str,
    limit: usize,
    schema_context: &str,
    role: &str,
) -> Result<QueryExecuteResponse, String> {
    post_json(
        "/query/execute",
        &QueryExecuteRequest {
            sql: sql.to_string(),
            limit: Some(limit),
            schema_context: Some(schema_context.to_string()),
        },
        role,
    )
    .await
}

pub async fn explain_query(
    sql: &str,
    schema_context: &str,
    role: &str,
) -> Result<QueryExplainResponse, String> {
    post_json(
        "/query/explain",
        &QueryExecuteRequest {
            sql: sql.to_string(),
            limit: None,
            schema_context: Some(schema_context.to_string()),
        },
        role,
    )
    .await
}

pub async fn get_query_history(
    search: &str,
    status: &str,
    limit: usize,
) -> Result<QueryHistoryResponse, String> {
    let mut path = format!("/query/history?limit={limit}");
    if !search.trim().is_empty() {
        let encoded = js_sys::encode_uri_component(search.trim());
        path.push_str(&format!("&search={}", String::from(encoded)));
    }
    if !status.is_empty() && status != "All" {
        path.push_str(&format!("&status={status}"));
    }
    get_json(&path, "ACCOUNTADMIN").await
}

pub async fn get_dashboard_summary(
    table_name: Option<&str>,
) -> Result<DashboardSummaryResponse, String> {
    let mut path = "/dashboard/summary".to_string();
    if let Some(t) = table_name.filter(|s| !s.trim().is_empty()) {
        let encoded = js_sys::encode_uri_component(t.trim());
        path.push_str(&format!("?table_name={}", String::from(encoded)));
    }
    get_json(&path, "ACCOUNTADMIN").await
}

pub async fn upload_csv(
    file: &File,
    schema_name: &str,
    table_name: &str,
    mode: &str,
    role: &str,
) -> Result<UploadCsvResponse, String> {
    let form = FormData::new().map_err(|_| "No se pudo crear FormData".to_string())?;
    form.append_with_blob_and_filename("file", file, &file.name())
        .map_err(|_| "No se pudo adjuntar archivo".to_string())?;
    form.append_with_str("schema_name", schema_name)
        .map_err(|_| "Error en schema_name".to_string())?;
    if !table_name.trim().is_empty() {
        form.append_with_str("table_name", table_name.trim())
            .map_err(|_| "Error en table_name".to_string())?;
    }
    form.append_with_str("mode", mode)
        .map_err(|_| "Error en mode".to_string())?;

    let headers = Headers::new().map_err(|_| "No se pudieron crear headers".to_string())?;
    let _ = headers.set("X-Teinor-Role", role);

    let opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(RequestMode::Cors);
    opts.set_headers(&headers);
    opts.set_body(&form);

    let window = web_sys::window().ok_or("No window")?;
    let resp_val = JsFuture::from(
        window.fetch_with_str_and_init(&format!("{API_BASE}/upload/csv"), &opts),
    )
    .await
    .map_err(|e| format!("Error de red subiendo CSV: {:?}", e))?;

    let resp: Response = resp_val
        .dyn_into()
        .map_err(|_| "Respuesta inválida".to_string())?;
    let body = JsFuture::from(resp.text().map_err(|_| "Error leyendo respuesta")?)
        .await
        .map_err(|_| "Error esperando texto")?
        .as_string()
        .unwrap_or_default();

    if resp.ok() {
        serde_json::from_str::<UploadCsvResponse>(&body)
            .map_err(|e| format!("Error JSON en carga: {e}"))
    } else if let Ok(err) = serde_json::from_str::<ErrorDetail>(&body) {
        Err(err.detail)
    } else {
        Err(format!("Error HTTP {}: {}", resp.status(), body))
    }
}

pub async fn get_import_history() -> Result<Vec<ImportHistoryItem>, String> {
    get_json("/upload/history", "ACCOUNTADMIN").await
}

pub async fn get_saved_queries() -> Result<Vec<SavedQueryRecord>, String> {
    get_json("/saved-queries", "ACCOUNTADMIN").await
}

pub async fn create_saved_query(
    name: &str,
    folder: &str,
    description: &str,
    sql: &str,
) -> Result<SavedQueryRecord, String> {
    post_json(
        "/saved-queries",
        &json!({ "name": name, "folder": folder, "description": description, "sql": sql }),
        "ACCOUNTADMIN",
    )
    .await
}

pub async fn update_saved_query(
    id: i64,
    name: &str,
    folder: &str,
    description: &str,
    sql: &str,
) -> Result<SavedQueryRecord, String> {
    put_json(
        &format!("/saved-queries/{id}"),
        &json!({ "name": name, "folder": folder, "description": description, "sql": sql }),
        "ACCOUNTADMIN",
    )
    .await
}

pub async fn delete_saved_query(id: i64) -> Result<(), String> {
    delete_req(&format!("/saved-queries/{id}"), "ACCOUNTADMIN").await
}

pub async fn get_catalog() -> Result<Vec<CatalogEntry>, String> {
    get_json("/catalog", "ACCOUNTADMIN").await
}

pub async fn update_catalog(
    table: &str,
    description: &str,
    owner: &str,
    role: &str,
) -> Result<CatalogEntry, String> {
    put_json(
        &format!("/catalog/{table}"),
        &json!({ "description": description, "owner": owner }),
        role,
    )
    .await
}

pub async fn get_pipelines() -> Result<Vec<PipelineItem>, String> {
    get_json("/pipelines", "ACCOUNTADMIN").await
}

pub async fn create_pipeline(
    name: &str,
    source_schema: &str,
    source_table: &str,
    target_schema: &str,
    target_table: &str,
    sql_query: &str,
    role: &str,
) -> Result<PipelineItem, String> {
    post_json(
        "/pipelines",
        &json!({
            "name": name,
            "source_schema": source_schema,
            "source_table": source_table,
            "target_schema": target_schema,
            "target_table": target_table,
            "sql_query": sql_query,
            "target_lag": "TARGET_LAG 15m"
        }),
        role,
    )
    .await
}

pub async fn run_pipeline(id: i64, role: &str) -> Result<PipelineRunResult, String> {
    post_empty(&format!("/pipelines/{id}/run"), role).await
}

pub async fn get_lineage() -> Result<Vec<LineageEdge>, String> {
    get_json("/lineage", "ACCOUNTADMIN").await
}

pub async fn get_table_snapshots(table: &str) -> Result<Vec<TableSnapshotItem>, String> {
    get_json(&format!("/tables/{table}/snapshots"), "ACCOUNTADMIN").await
}

pub async fn restore_table_snapshot(
    table: &str,
    snapshot_id: i64,
    role: &str,
) -> Result<TableSnapshotItem, String> {
    post_empty(&format!("/tables/{table}/restore/{snapshot_id}"), role).await
}

pub async fn clone_table(
    schema: &str,
    table: &str,
    target_schema: &str,
    target_table: &str,
    role: &str,
) -> Result<CloneTableResponse, String> {
    post_json(
        &format!("/tables/{schema}/{table}/clone"),
        &json!({ "target_schema": target_schema, "target_table": target_table }),
        role,
    )
    .await
}

pub async fn get_semantic_views() -> Result<Vec<SemanticViewItem>, String> {
    get_json("/semantic-views", "ACCOUNTADMIN").await
}

pub async fn create_semantic_view(
    name: &str,
    base_table: &str,
    description: &str,
    dimensions: Vec<String>,
    metrics: Vec<String>,
    role: &str,
) -> Result<SemanticViewItem, String> {
    post_json(
        "/semantic-views",
        &json!({
            "name": name,
            "base_table": base_table,
            "description": description,
            "dimensions": dimensions,
            "metrics": metrics
        }),
        role,
    )
    .await
}

pub async fn delete_semantic_view(id: i64) -> Result<(), String> {
    delete_req(&format!("/semantic-views/{id}"), "ACCOUNTADMIN").await
}

pub async fn get_agents() -> Result<Vec<AgentRecord>, String> {
    get_json("/agents", "ACCOUNTADMIN").await
}

pub async fn create_agent(
    name: &str,
    description: &str,
    system_prompt: &str,
    semantic_view: &str,
) -> Result<AgentRecord, String> {
    post_json(
        "/agents",
        &json!({
            "name": name,
            "description": description,
            "system_prompt": system_prompt,
            "semantic_view": semantic_view
        }),
        "ACCOUNTADMIN",
    )
    .await
}

pub async fn delete_agent(id: i64) -> Result<(), String> {
    delete_req(&format!("/agents/{id}"), "ACCOUNTADMIN").await
}

pub async fn ask_agent(id: i64, question: &str, role: &str) -> Result<AgentAskResponse, String> {
    post_json(&format!("/agents/{id}/ask"), &json!({ "question": question }), role).await
}

pub async fn get_mcp_tools() -> Result<Vec<McpToolRecord>, String> {
    get_json("/mcp/tools", "ACCOUNTADMIN").await
}

pub async fn get_ml_models() -> Result<Vec<MlModelRecord>, String> {
    get_json("/ml/models", "ACCOUNTADMIN").await
}

pub async fn create_ml_model(
    name: &str,
    task: &str,
    target_table: &str,
    target_column: &str,
    role: &str,
) -> Result<MlModelRecord, String> {
    post_json(
        "/ml/models",
        &json!({
            "name": name,
            "task": task,
            "target_table": target_table,
            "target_column": target_column,
            "schema_name": "gold"
        }),
        role,
    )
    .await
}

pub async fn delete_ml_model(id: i64) -> Result<(), String> {
    delete_req(&format!("/ml/models/{id}"), "ACCOUNTADMIN").await
}

pub async fn predict_ml_model(id: i64) -> Result<MlPredictResponse, String> {
    post_empty(&format!("/ml/models/{id}/predict"), "ACCOUNTADMIN").await
}

pub async fn get_roles() -> Result<Vec<RbacRoleRecord>, String> {
    get_json("/governance/roles", "ACCOUNTADMIN").await
}

pub async fn get_automations() -> Result<Vec<AutomationRecord>, String> {
    get_json("/automations", "ACCOUNTADMIN").await
}

pub async fn run_automation(id: i64) -> Result<AutomationRunResponse, String> {
    post_empty(&format!("/automations/{id}/run"), "ACCOUNTADMIN").await
}
