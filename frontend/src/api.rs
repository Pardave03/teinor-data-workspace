use gloo_net::http::Request;
use serde::Serialize;
use serde_json::json;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{File, FormData, RequestInit, RequestMode, Response};

use crate::models::{
    CatalogEntry, ColumnInfo, CreateTableResponse, DashboardSummaryResponse, DatabaseTreeResponse,
    EditorSaveOutcome, ErrorDetail, HealthResponse, QueryExecuteRequest, QueryExecuteResponse,
    QueryExplainResponse, QueryHistoryItem, QueryHistoryResponse, SavedQueryRecord,
    TableDetailResponse, UploadCsvResponse, UploadHistoryItem, WorkspaceFileListResponse,
    WorkspaceFileRecord, WorkspaceFileSummary, WorkspaceFolderListResponse, WorkspaceFolderRecord,
    WorkspaceListResponse, WorkspaceRecord,
};

const COMPILED_API_BASE: Option<&str> = option_env!("TEINOR_API_BASE");

pub fn api_base() -> String {
    if let Some(configured) = COMPILED_API_BASE {
        let trimmed = configured.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            if trimmed.ends_with("/api") {
                return trimmed.to_string();
            }
            return format!("{trimmed}/api");
        }
    }
    let host = web_sys::window()
        .and_then(|w| w.location().hostname().ok())
        .unwrap_or_default();
    if host == "localhost" {
        "http://localhost:8000/api".to_string()
    } else {
        "http://127.0.0.1:8000/api".to_string()
    }
}

async fn parse_json<T: serde::de::DeserializeOwned>(
    resp: gloo_net::http::Response,
) -> Result<T, String> {
    if resp.ok() {
        resp.json::<T>()
            .await
            .map_err(|e| format!("Error al interpretar la respuesta JSON: {e}"))
    } else if let Ok(err) = resp.json::<ErrorDetail>().await {
        Err(err.detail)
    } else {
        Err(format!("Error HTTP {}", resp.status()))
    }
}

async fn get_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let base = api_base();
    let url = format!("{base}{path}");
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Sin conexión con el servidor FastAPI ({base}): {e}"))?;
    parse_json(resp).await
}

async fn post_json<B: Serialize, T: serde::de::DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    let base = api_base();
    let url = format!("{base}{path}");
    let resp = Request::post(&url)
        .json(body)
        .map_err(|e| format!("Error al serializar la solicitud: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Sin conexión con el servidor FastAPI ({base}): {e}"))?;
    parse_json(resp).await
}

async fn put_json<B: Serialize, T: serde::de::DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    let base = api_base();
    let url = format!("{base}{path}");
    let resp = Request::put(&url)
        .json(body)
        .map_err(|e| format!("Error al serializar la solicitud: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Sin conexión con el servidor FastAPI ({base}): {e}"))?;
    parse_json(resp).await
}

async fn patch_json<B: Serialize, T: serde::de::DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, String> {
    let base = api_base();
    let url = format!("{base}{path}");
    let resp = Request::patch(&url)
        .json(body)
        .map_err(|e| format!("Error al serializar la solicitud: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Sin conexión con el servidor FastAPI ({base}): {e}"))?;
    parse_json(resp).await
}

async fn delete_req(path: &str) -> Result<(), String> {
    let base = api_base();
    let url = format!("{base}{path}");
    let resp = Request::delete(&url)
        .send()
        .await
        .map_err(|e| format!("Sin conexión con el servidor FastAPI ({base}): {e}"))?;
    if resp.ok() {
        Ok(())
    } else if let Ok(err) = resp.json::<ErrorDetail>().await {
        Err(err.detail)
    } else {
        Err(format!("Error HTTP {}", resp.status()))
    }
}

pub async fn get_health() -> Result<HealthResponse, String> {
    get_json("/health").await
}

pub async fn get_database_tree() -> Result<DatabaseTreeResponse, String> {
    get_json("/databases/tree").await
}

pub async fn get_table_details(schema: &str, table: &str) -> Result<TableDetailResponse, String> {
    let enc_schema = String::from(js_sys::encode_uri_component(schema));
    let enc_table = String::from(js_sys::encode_uri_component(table));
    get_json(&format!("/databases/tables/{enc_schema}/{enc_table}")).await
}

pub async fn create_table(
    schema_name: &str,
    table_name: &str,
    description: &str,
    columns: Vec<ColumnInfo>,
) -> Result<CreateTableResponse, String> {
    post_json(
        "/databases/tables",
        &json!({
            "schema_name": schema_name,
            "table_name": table_name,
            "description": description,
            "columns": columns
        }),
    )
    .await
}

pub async fn get_catalog() -> Result<Vec<CatalogEntry>, String> {
    get_json("/catalog").await
}

pub async fn update_catalog(
    table: &str,
    description: &str,
    owner: &str,
) -> Result<CatalogEntry, String> {
    let enc_table = String::from(js_sys::encode_uri_component(table));
    put_json(
        &format!("/catalog/{enc_table}"),
        &json!({ "description": description, "owner": owner }),
    )
    .await
}

pub async fn execute_query(sql: &str, limit: usize) -> Result<QueryExecuteResponse, String> {
    let clamped = limit.clamp(1, 5000);
    post_json(
        "/query/execute",
        &QueryExecuteRequest {
            sql: sql.to_string(),
            limit: clamped,
        },
    )
    .await
}

pub async fn explain_query(sql: &str) -> Result<QueryExplainResponse, String> {
    post_json(
        "/query/explain",
        &QueryExecuteRequest {
            sql: sql.to_string(),
            limit: 500,
        },
    )
    .await
}

pub async fn get_query_history(
    search: &str,
    status: &str,
    limit: usize,
) -> Result<QueryHistoryResponse, String> {
    let clamped = limit.clamp(1, 200);
    let mut path = format!("/query/history?limit={clamped}");
    if !search.trim().is_empty() {
        let encoded = String::from(js_sys::encode_uri_component(search.trim()));
        path.push_str(&format!("&search={encoded}"));
    }
    if matches!(status, "Success" | "Failed") {
        path.push_str(&format!("&status={status}"));
    }
    get_json(&path).await
}

pub async fn get_query_history_by_id(id: i64) -> Result<QueryHistoryItem, String> {
    get_json(&format!("/query/history/{id}")).await
}

pub async fn get_saved_queries() -> Result<Vec<SavedQueryRecord>, String> {
    get_json("/saved-queries").await
}

pub async fn create_saved_query(
    name: &str,
    folder: &str,
    description: &str,
    sql: &str,
) -> Result<SavedQueryRecord, String> {
    post_json(
        "/saved-queries",
        &json!({
            "name": name,
            "folder": folder,
            "description": description,
            "sql": sql
        }),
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
        &json!({
            "name": name,
            "folder": folder,
            "description": description,
            "sql": sql
        }),
    )
    .await
}

pub async fn delete_saved_query(id: i64) -> Result<(), String> {
    delete_req(&format!("/saved-queries/{id}")).await
}

pub const WORKSPACES_404_PREFIX: &str = "WORKSPACES_UNDEPLOYED:";

pub fn is_workspaces_undeployed_err(err: &str) -> bool {
    err.starts_with(WORKSPACES_404_PREFIX)
}

pub fn format_api_error(err: &str) -> &str {
    err.strip_prefix(WORKSPACES_404_PREFIX)
        .map(str::trim)
        .unwrap_or(err)
}

pub async fn get_workspaces() -> Result<Vec<WorkspaceRecord>, String> {
    let base = api_base();
    let url = format!("{base}/workspaces");
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Sin conexión con el servidor FastAPI ({base}): {e}"))?;
    if resp.status() == 404 {
        return Err(format!(
            "{WORKSPACES_404_PREFIX} El backend en ({base}) respondió 404 para /workspaces. Falta desplegar el commit 3f29d86 (feat/database-completion) en Render."
        ));
    }
    let parsed: WorkspaceListResponse = parse_json(resp).await?;
    Ok(parsed.items)
}

pub async fn create_workspace(name: &str, description: &str) -> Result<WorkspaceRecord, String> {
    post_json(
        "/workspaces",
        &json!({
            "name": name,
            "description": description
        }),
    )
    .await
}

pub async fn get_workspace(workspace_id: i64) -> Result<WorkspaceRecord, String> {
    get_json(&format!("/workspaces/{workspace_id}")).await
}

pub async fn get_workspace_files(workspace_id: i64) -> Result<Vec<WorkspaceFileSummary>, String> {
    let parsed: WorkspaceFileListResponse =
        get_json(&format!("/workspaces/{workspace_id}/files")).await?;
    Ok(parsed.items)
}

pub async fn create_workspace_file(
    workspace_id: i64,
    name: &str,
    content: &str,
    folder_id: Option<i64>,
) -> Result<WorkspaceFileRecord, String> {
    let created: WorkspaceFileRecord = post_json(
        &format!("/workspaces/{workspace_id}/files"),
        &json!({
            "name": name,
            "content": content,
            "folder_id": folder_id
        }),
    )
    .await?;
    // Backward compatibility if Render backend is briefly still on pre-f010c76.
    if folder_id.is_some() && created.folder_id != folder_id {
        return move_workspace_file(workspace_id, created.id, folder_id).await;
    }
    Ok(created)
}

pub async fn get_workspace_file(
    workspace_id: i64,
    file_id: i64,
) -> Result<WorkspaceFileRecord, String> {
    get_json(&format!("/workspaces/{workspace_id}/files/{file_id}")).await
}

pub async fn update_workspace_file(
    workspace_id: i64,
    file_id: i64,
    name: &str,
    content: &str,
) -> Result<WorkspaceFileRecord, String> {
    put_json(
        &format!("/workspaces/{workspace_id}/files/{file_id}"),
        &json!({
            "name": name,
            "content": content
        }),
    )
    .await
}

pub async fn save_workspace_editor_file(
    workspace_id: i64,
    file_id: i64,
    file_name: &str,
    content: &str,
    expected_updated_at: &str,
) -> Result<EditorSaveOutcome, String> {
    let base = api_base();
    let url = format!("{base}/workspaces/{workspace_id}/files/{file_id}/editor-save");
    let resp = Request::put(&url)
        .json(&json!({
            "content": content,
            "expected_updated_at": expected_updated_at
        }))
        .map_err(|e| format!("Error al serializar la solicitud: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Sin conexión con el servidor FastAPI ({base}): {e}"))?;

    if resp.ok() {
        let saved = resp
            .json::<WorkspaceFileRecord>()
            .await
            .map_err(|e| format!("Error al interpretar la respuesta JSON: {e}"))?;
        return Ok(EditorSaveOutcome::Saved(saved));
    }

    let status = resp.status();
    let raw_body = resp.text().await.unwrap_or_default();
    if status == 409 {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw_body) {
            if let Some(detail_obj) = val.get("detail").and_then(|d| d.as_object()) {
                let message = detail_obj
                    .get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("El archivo cambió desde que se abrió. Recárgalo antes de guardar.")
                    .to_string();
                let current_updated_at = detail_obj
                    .get("current_updated_at")
                    .and_then(|u| u.as_str())
                    .unwrap_or_default()
                    .to_string();
                return Ok(EditorSaveOutcome::Conflict {
                    message,
                    current_updated_at,
                });
            }
            if let Some(detail_str) = val.get("detail").and_then(|d| d.as_str()) {
                return Err(detail_str.to_string());
            }
        }
        return Err("Conflicto (409) al guardar el archivo.".to_string());
    }

    if let Ok(err) = serde_json::from_str::<ErrorDetail>(&raw_body) {
        if status == 404 && err.detail.eq_ignore_ascii_case("Not Found") {
            let updated = update_workspace_file(workspace_id, file_id, file_name, content).await?;
            return Ok(EditorSaveOutcome::Saved(updated));
        }
        return Err(err.detail);
    }

    Err(format!("Error HTTP {status}"))
}

pub async fn delete_workspace_file(workspace_id: i64, file_id: i64) -> Result<(), String> {
    delete_req(&format!("/workspaces/{workspace_id}/files/{file_id}")).await
}

pub async fn duplicate_workspace_file(
    workspace_id: i64,
    file_id: i64,
    name: Option<&str>,
) -> Result<WorkspaceFileRecord, String> {
    let trimmed = name.map(str::trim).filter(|s| !s.is_empty());
    let path = format!("/workspaces/{workspace_id}/files/{file_id}/duplicate");
    if let Some(custom_name) = trimmed {
        post_json(&path, &json!({ "name": custom_name })).await
    } else {
        let base = api_base();
        let url = format!("{base}{path}");
        let resp = Request::post(&url)
            .send()
            .await
            .map_err(|e| format!("Sin conexión con el servidor FastAPI ({base}): {e}"))?;
        parse_json(resp).await
    }
}

pub async fn get_workspace_folders(
    workspace_id: i64,
) -> Result<Vec<WorkspaceFolderRecord>, String> {
    let parsed: WorkspaceFolderListResponse =
        get_json(&format!("/workspaces/{workspace_id}/folders")).await?;
    Ok(parsed.items)
}

pub async fn create_workspace_folder(
    workspace_id: i64,
    name: &str,
    parent_folder_id: Option<i64>,
) -> Result<WorkspaceFolderRecord, String> {
    post_json(
        &format!("/workspaces/{workspace_id}/folders"),
        &json!({
            "name": name,
            "parent_folder_id": parent_folder_id
        }),
    )
    .await
}

pub async fn get_workspace_folder(
    workspace_id: i64,
    folder_id: i64,
) -> Result<WorkspaceFolderRecord, String> {
    get_json(&format!("/workspaces/{workspace_id}/folders/{folder_id}")).await
}

pub async fn rename_workspace_folder(
    workspace_id: i64,
    folder_id: i64,
    name: &str,
) -> Result<WorkspaceFolderRecord, String> {
    put_json(
        &format!("/workspaces/{workspace_id}/folders/{folder_id}"),
        &json!({ "name": name }),
    )
    .await
}

pub async fn move_workspace_folder(
    workspace_id: i64,
    folder_id: i64,
    parent_folder_id: Option<i64>,
) -> Result<WorkspaceFolderRecord, String> {
    patch_json(
        &format!("/workspaces/{workspace_id}/folders/{folder_id}/move"),
        &json!({ "parent_folder_id": parent_folder_id }),
    )
    .await
}

pub async fn delete_workspace_folder(workspace_id: i64, folder_id: i64) -> Result<(), String> {
    delete_req(&format!("/workspaces/{workspace_id}/folders/{folder_id}")).await
}

pub async fn get_folder_files(
    workspace_id: i64,
    folder_id: i64,
) -> Result<Vec<WorkspaceFileSummary>, String> {
    let parsed: WorkspaceFileListResponse =
        get_json(&format!("/workspaces/{workspace_id}/folders/{folder_id}/files")).await?;
    Ok(parsed.items)
}

pub async fn move_workspace_file(
    workspace_id: i64,
    file_id: i64,
    folder_id: Option<i64>,
) -> Result<WorkspaceFileRecord, String> {
    patch_json(
        &format!("/workspaces/{workspace_id}/files/{file_id}/move"),
        &json!({ "folder_id": folder_id }),
    )
    .await
}

pub async fn get_dashboard_summary(
    table_name: Option<&str>,
) -> Result<DashboardSummaryResponse, String> {
    let mut path = "/dashboard/summary".to_string();
    if let Some(t) = table_name.filter(|s| !s.trim().is_empty()) {
        let encoded = String::from(js_sys::encode_uri_component(t.trim()));
        path.push_str(&format!("?table_name={encoded}"));
    }
    get_json(&path).await
}

pub async fn get_upload_history(limit: usize) -> Result<Vec<UploadHistoryItem>, String> {
    let clamped = limit.clamp(1, 200);
    get_json(&format!("/upload/history?limit={clamped}")).await
}

pub async fn upload_csv(
    file: &File,
    schema_name: &str,
    table_name: &str,
    mode: &str,
) -> Result<UploadCsvResponse, String> {
    let form = FormData::new().map_err(|_| "No se pudo preparar el formulario.".to_string())?;
    form.append_with_blob_and_filename("file", file, &file.name())
        .map_err(|_| "No se pudo adjuntar el archivo CSV.".to_string())?;
    form.append_with_str("schema_name", schema_name)
        .map_err(|_| "Esquema inválido.".to_string())?;
    if !table_name.trim().is_empty() {
        form.append_with_str("table_name", table_name.trim())
            .map_err(|_| "Nombre de tabla inválido.".to_string())?;
    }
    form.append_with_str("mode", mode)
        .map_err(|_| "Modo de carga inválido.".to_string())?;

    let opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(RequestMode::Cors);
    opts.set_body(&form);

    let window = web_sys::window().ok_or_else(|| "Ventana no disponible.".to_string())?;
    let base = api_base();
    let url = format!("{base}/upload/csv");
    let resp_val = JsFuture::from(window.fetch_with_str_and_init(&url, &opts))
        .await
        .map_err(|e| format!("Sin conexión con el servidor FastAPI ({base}): {e:?}"))?;

    let resp: Response = resp_val
        .dyn_into()
        .map_err(|_| "Respuesta HTTP inválida.".to_string())?;
    let body = JsFuture::from(
        resp.text()
            .map_err(|_| "No se pudo leer la respuesta del servidor.".to_string())?,
    )
    .await
    .map_err(|_| "Error esperando la respuesta del servidor.".to_string())?
    .as_string()
    .unwrap_or_default();

    if resp.ok() {
        serde_json::from_str::<UploadCsvResponse>(&body)
            .map_err(|e| format!("Error al interpretar la respuesta de carga: {e}"))
    } else if let Ok(err) = serde_json::from_str::<ErrorDetail>(&body) {
        Err(err.detail)
    } else {
        Err(format!("Error HTTP {}: {}", resp.status(), body))
    }
}
