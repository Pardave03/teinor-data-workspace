use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::api;
use crate::components::icons::{
    icon_alert, icon_arrow_right, icon_folder, icon_history, icon_plus, icon_table, icon_upload,
};
use crate::models::{
    format_int_commas, DashboardSummaryResponse, DatabaseTreeResponse, HealthResponse, NavSection,
    QueryHistoryItem,
};

#[derive(Properties, PartialEq)]
pub struct HomePageProps {
    pub health: Option<HealthResponse>,
    pub db_tree: Option<DatabaseTreeResponse>,
    pub on_navigate: Callback<NavSection>,
    pub on_new_worksheet: Callback<()>,
    pub on_open_sql: Callback<(String, String)>,
    pub on_open_table: Callback<(String, String)>,
    pub on_refresh_all: Callback<()>,
}

#[function_component(HomePage)]
pub fn home_page(props: &HomePageProps) -> Html {
    let summary = use_state(|| None::<DashboardSummaryResponse>);
    let recent = use_state(Vec::<QueryHistoryItem>::new);
    let loading = use_state(|| true);
    let error = use_state(|| None::<String>);

    {
        let summary = summary.clone();
        let recent = recent.clone();
        let loading = loading.clone();
        let error = error.clone();
        let dep = props.db_tree.as_ref().map(DatabaseTreeResponse::total_tables);
        use_effect_with(dep, move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                match api::get_dashboard_summary(None).await {
                    Ok(s) => summary.set(Some(s)),
                    Err(e) => error.set(Some(e)),
                }
                if let Ok(hist) = api::get_query_history("", "", 8).await {
                    recent.set(hist.items);
                }
                loading.set(false);
            });
            || ()
        });
    }

    let bronze_tables = props
        .db_tree
        .as_ref()
        .map(|t| t.tables_for("bronze").to_vec())
        .unwrap_or_default();
    let silver_tables = props
        .db_tree
        .as_ref()
        .map(|t| t.tables_for("silver").to_vec())
        .unwrap_or_default();
    let gold_tables = props
        .db_tree
        .as_ref()
        .map(|t| t.tables_for("gold").to_vec())
        .unwrap_or_default();

    let total_tables = summary
        .as_ref()
        .map(|s| s.total_tables)
        .unwrap_or(bronze_tables.len() + silver_tables.len() + gold_tables.len());
    let total_records = summary.as_ref().map(|s| s.total_records).unwrap_or(0);
    let ok_queries = recent.iter().filter(|q| q.status == "Success").count();
    let db_ok = props
        .health
        .as_ref()
        .map(|h| h.db_connected)
        .unwrap_or(false);
    let db_path = props
        .health
        .as_ref()
        .map(|h| h.db_path.as_str())
        .unwrap_or("sqlite");

    let layers: [(&str, &str, &str, &[String]); 3] = [
        ("bronze", "Bronze", "Ingesta cruda (CSV)", &bronze_tables),
        ("silver", "Silver", "Datos depurados", &silver_tables),
        ("gold", "Gold", "Analítica y reportes", &gold_tables),
    ];

    html! {
        <div class="page-scroll">
            <div class="page-container">
                <div class="page-header">
                    <div>
                        <div class="row-wrap" style="gap: 10px;">
                            <h1 class="page-title">{ "TEINOR Data Workspace" }</h1>
                            { if db_ok {
                                html! {
                                    <span class="badge badge-ok">
                                        <span class="status-dot ok" style="box-shadow: none;" />
                                        <span>{ format!("FastAPI · {db_path}") }</span>
                                    </span>
                                }
                            } else {
                                html! {
                                    <button class="badge badge-err" style="cursor: pointer;" onclick={props.on_refresh_all.reform(|_| ())}>
                                        <span class="status-dot err" style="box-shadow: none;" />
                                        <span>{ "Sin conexión · Reintentar" }</span>
                                    </button>
                                }
                            } }
                        </div>
                        <p class="page-desc">
                            { "Espacio de análisis sobre SQLite para ingestar archivos CSV, explorar esquemas Medallion, ejecutar SQL y visualizar métricas." }
                        </p>
                    </div>
                    <div class="row-wrap">
                        <button class="btn" onclick={props.on_navigate.reform(|_| NavSection::Workspaces)}>
                            { icon_folder(13) }
                            <span>{ "Workspaces" }</span>
                        </button>
                        <button class="btn" onclick={props.on_navigate.reform(|_| NavSection::Upload)}>
                            { icon_upload(13) }
                            <span>{ "Cargar CSV" }</span>
                        </button>
                        <button class="btn btn-primary" onclick={props.on_new_worksheet.reform(|_| ())}>
                            { icon_plus(13) }
                            <span>{ "Nuevo Worksheet" }</span>
                        </button>
                    </div>
                </div>

                { if let Some(err) = (*error).as_ref() {
                    html! {
                        <div class="alert alert-err">
                            { icon_alert(15) }
                            <span>{ err }</span>
                        </div>
                    }
                } else { html! {} } }

                <div class="kpi-grid">
                    <div class="kpi-card">
                        <span class="kpi-label">{ "Tablas en catálogo" }</span>
                        <span class="kpi-value">{ if *loading { "—".into() } else { format_int_commas(total_tables as i64) } }</span>
                        <span class="kpi-sub tabular">
                            { format!("{} Bronze · {} Silver · {} Gold", bronze_tables.len(), silver_tables.len(), gold_tables.len()) }
                        </span>
                    </div>
                    <div class="kpi-card">
                        <span class="kpi-label">{ "Registros totales" }</span>
                        <span class="kpi-value">{ if *loading { "—".into() } else { format_int_commas(total_records) } }</span>
                        <span class="kpi-sub">
                            { summary
                                .as_ref()
                                .and_then(|s| s.analyzed_table.as_deref())
                                .map(|t| format!("Tabla más reciente: {t}"))
                                .unwrap_or_else(|| "Sin tablas cargadas aún".into()) }
                        </span>
                    </div>
                    <div class="kpi-card">
                        <span class="kpi-label">{ "Consultas recientes" }</span>
                        <span class="kpi-value">{ if *loading { "—".into() } else { recent.len().to_string() } }</span>
                        <span class="kpi-sub tabular">
                            { format!("{ok_queries} exitosas de últimas {}", recent.len()) }
                        </span>
                    </div>
                    <div class="kpi-card">
                        <span class="kpi-label">{ "Motor SQL" }</span>
                        <span class="kpi-value" style="font-size: 18px; padding-top: 3px;">
                            { if db_ok { "Operativo" } else { "Offline" } }
                        </span>
                        <span class="kpi-sub">{ "SQLite solo lectura (SELECT / WITH)" }</span>
                    </div>
                </div>

                <div class="home-grid">
                    <div class="card">
                        <div class="card-header">
                            <span class="card-title">
                                { icon_history(14) }
                                <span>{ "Actividad reciente" }</span>
                            </span>
                            <button
                                class="btn btn-sm btn-ghost"
                                onclick={props.on_navigate.reform(|_| NavSection::History)}
                            >
                                <span>{ "Ver historial" }</span>
                                { icon_arrow_right(12) }
                            </button>
                        </div>

                        { if recent.is_empty() {
                            html! {
                                <div class="empty-state">
                                    { icon_history(20) }
                                    <div class="empty-state-title">
                                        { if *loading { "Cargando actividad…" } else { "Sin consultas ejecutadas" } }
                                    </div>
                                    <div class="empty-state-desc">
                                        { "Abre un SQL Worksheet para ejecutar tu primera consulta sobre SQLite." }
                                    </div>
                                    <button class="btn btn-sm btn-primary" onclick={props.on_new_worksheet.reform(|_| ())}>
                                        { icon_plus(12) }
                                        <span>{ "Crear Worksheet" }</span>
                                    </button>
                                </div>
                            }
                        } else {
                            html! {
                                <div style="overflow-x: auto;">
                                    <table class="simple-table">
                                        <thead>
                                            <tr>
                                                <th>{ "Estado" }</th>
                                                <th>{ "Consulta SQL" }</th>
                                                <th style="text-align: right;">{ "Filas" }</th>
                                                <th style="text-align: right;">{ "Tiempo" }</th>
                                                <th></th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            { for recent.iter().map(|item| {
                                                let ok = item.status == "Success";
                                                let sql_c = item.query_text.clone();
                                                let title_c = format!("Query #{}", item.id);
                                                let open_cb = props.on_open_sql.reform(move |_| (sql_c.clone(), title_c.clone()));
                                                html! {
                                                    <tr>
                                                        <td style="width: 78px;">
                                                            <span class="row" style="gap: 6px;">
                                                                <span class={if ok { "status-dot ok" } else { "status-dot err" }} style="box-shadow: none;" />
                                                                <span style="font-size: 11.5px; color: var(--text-secondary);">
                                                                    { if ok { "OK" } else { "Error" } }
                                                                </span>
                                                            </span>
                                                        </td>
                                                        <td class="mono truncate" style="max-width: 340px; font-size: 11.5px;" title={item.query_text.clone()}>
                                                            { &item.query_text }
                                                        </td>
                                                        <td class="mono tabular" style="text-align: right; font-size: 11.5px; color: var(--text-secondary);">
                                                            { format_int_commas(item.rows_returned) }
                                                        </td>
                                                        <td class="mono tabular" style="text-align: right; font-size: 11.5px; color: var(--text-muted); white-space: nowrap;">
                                                            { format!("{:.1} ms", item.duration_ms) }
                                                        </td>
                                                        <td style="width: 68px; text-align: right;">
                                                            <button class="btn btn-sm" onclick={open_cb}>{ "Abrir" }</button>
                                                        </td>
                                                    </tr>
                                                }
                                            }) }
                                        </tbody>
                                    </table>
                                </div>
                            }
                        } }
                    </div>

                    <div class="card">
                        <div class="card-header">
                            <span class="card-title">
                                { icon_table(14) }
                                <span>{ "Capas Medallion" }</span>
                            </span>
                            <button
                                class="btn btn-sm btn-ghost"
                                onclick={props.on_navigate.reform(|_| NavSection::Databases)}
                            >
                                <span>{ "Explorar" }</span>
                                { icon_arrow_right(12) }
                            </button>
                        </div>
                        <div class="card-body stack" style="gap: 10px;">
                            { for layers.iter().map(|(key, label, desc, tables)| {
                                let dot_cls = format!("layer-dot {key}");
                                let badge_cls = format!("badge badge-{key}");
                                html! {
                                    <div class="medallion-item">
                                        <div class="row-between">
                                            <div class="row" style="gap: 7px;">
                                                <span class={dot_cls} />
                                                <strong style="font-size: 12.5px;">{ *label }</strong>
                                                <span class="muted" style="font-size: 11px;">{ *desc }</span>
                                            </div>
                                            <span class={badge_cls}>{ format!("{}", tables.len()) }</span>
                                        </div>
                                        { if tables.is_empty() {
                                            html! {
                                                <div class="row-between" style="font-size: 11.5px; color: var(--text-faint);">
                                                    <span>{ "Sin tablas en esta capa." }</span>
                                                    <button
                                                        class="btn btn-sm btn-ghost"
                                                        style="height: 22px; padding: 0 6px; font-size: 11px; color: var(--brand);"
                                                        onclick={props.on_navigate.reform(|_| NavSection::Upload)}
                                                    >
                                                        { "Subir CSV" }
                                                    </button>
                                                </div>
                                            }
                                        } else {
                                            html! {
                                                <div class="row-wrap" style="gap: 5px;">
                                                    { for tables.iter().take(6).map(|tbl| {
                                                        let s = (*key).to_string();
                                                        let t = tbl.clone();
                                                        let cb = props.on_open_table.reform(move |_| (s.clone(), t.clone()));
                                                        html! {
                                                            <button class="table-chip" onclick={cb} title={format!("Inspeccionar {key}.{tbl}")}>
                                                                { icon_table(10) }
                                                                <span>{ tbl }</span>
                                                            </button>
                                                        }
                                                    }) }
                                                    { if tables.len() > 6 {
                                                        html! {
                                                            <span class="muted" style="font-size: 11px; padding-left: 2px;">
                                                                { format!("+{} más", tables.len() - 6) }
                                                            </span>
                                                        }
                                                    } else { html! {} } }
                                                </div>
                                            }
                                        } }
                                    </div>
                                }
                            }) }
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}
