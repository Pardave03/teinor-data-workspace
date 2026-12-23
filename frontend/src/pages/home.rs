use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::api;
use crate::models::{
    DashboardSummaryResponse, DatabaseTreeResponse, HealthResponse, NavSection, QueryHistoryItem,
};

#[derive(Properties, PartialEq)]
pub struct HomePageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub on_navigate: Callback<NavSection>,
    pub on_new_sql: Callback<()>,
    pub on_reuse_sql: Callback<(String, String)>,
}

#[function_component(HomePage)]
pub fn home_page(props: &HomePageProps) -> Html {
    let health = use_state(|| None::<HealthResponse>);
    let summary = use_state(|| None::<DashboardSummaryResponse>);
    let recent = use_state(Vec::<QueryHistoryItem>::new);
    let loading = use_state(|| true);
    let error = use_state(|| None::<String>);

    {
        let health = health.clone();
        let summary = summary.clone();
        let recent = recent.clone();
        let loading = loading.clone();
        let error = error.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                match api::get_health().await {
                    Ok(h) => health.set(Some(h)),
                    Err(e) => error.set(Some(e)),
                }
                if let Ok(s) = api::get_dashboard_summary(None).await {
                    summary.set(Some(s));
                }
                if let Ok(hist) = api::get_query_history("", "", 6).await {
                    recent.set(hist.items);
                }
                loading.set(false);
            });
            || ()
        });
    }

    let bronze_n = props.db_tree.as_ref().map(|t| t.tables_for("bronze").len()).unwrap_or(0);
    let silver_n = props.db_tree.as_ref().map(|t| t.tables_for("silver").len()).unwrap_or(0);
    let gold_n = props.db_tree.as_ref().map(|t| t.tables_for("gold").len()).unwrap_or(0);
    let total_tables = summary
        .as_ref()
        .map(|s| s.total_tables)
        .unwrap_or(bronze_n + silver_n + gold_n);
    let total_records = summary.as_ref().map(|s| s.total_records).unwrap_or(0);
    let db_ok = health.as_ref().map(|h| h.db_connected).unwrap_or(false);

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "TEINOR DATA WORKSPACE" }</h1>
                        { if db_ok {
                            html! {
                                <span class="pill pill-ok">
                                    { format!("100% Rust · {}", health.as_ref().map(|h| h.db_path.as_str()).unwrap_or("sqlite")) }
                                </span>
                            }
                        } else {
                            html! { <span class="pill pill-warn">{ "Backend desconectado" }</span> }
                        } }
                    </div>
                    <p class="page-desc">
                        { "Panel conectado a la API FastAPI (Python + SQLite) desde el frontend Rust + Yew + WebAssembly." }
                    </p>
                </div>
                <div class="row-gap">
                    <button class="btn" onclick={props.on_navigate.reform(|_| NavSection::Upload)}>{ "↑ Subir CSV" }</button>
                    <button class="btn btn-primary" onclick={props.on_new_sql.reform(|_| ())}>{ "+ Nueva consulta SQL" }</button>
                </div>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            <div class="grid-4">
                <div class="kpi-card">
                    <span class="kpi-label">{ "Tablas registradas" }</span>
                    <span class="kpi-value">{ if *loading { "...".into() } else { total_tables.to_string() } }</span>
                    <span class="kpi-hint">{ "Bronze + Silver + Gold" }</span>
                </div>
                <div class="kpi-card">
                    <span class="kpi-label">{ "Registros totales" }</span>
                    <span class="kpi-value">{ if *loading { "...".into() } else { total_records.to_string() } }</span>
                    <span class="kpi-hint">
                        { summary.as_ref().and_then(|s| s.analyzed_table.as_deref()).map(|t| format!("Última analizada: {t}")).unwrap_or_else(|| "SQLite en vivo".into()) }
                    </span>
                </div>
                <div class="kpi-card">
                    <span class="kpi-label">{ "Consultas recientes" }</span>
                    <span class="kpi-value">{ if *loading { "...".into() } else { recent.len().to_string() } }</span>
                    <span class="kpi-hint">{ "Historial SQL activo" }</span>
                </div>
                <div class="kpi-card">
                    <span class="kpi-label">{ "Stack activo" }</span>
                    <span class="kpi-value">{ if db_ok { "Operativo" } else { "Offline" } }</span>
                    <span class="kpi-hint">{ "FastAPI + SQLite · Rust / Yew / WASM" }</span>
                </div>
            </div>

            <div class="card">
                <div class="card-header">
                    <span>{ "Capas de datos (Bronze / Silver / Gold)" }</span>
                    <span class="pill pill-brand">{ "En vivo" }</span>
                </div>
                <div class="medallion-grid">
                    <button class="medallion-cell" onclick={props.on_navigate.reform(|_| NavSection::Bronze)}>
                        <div class="row-between">
                            <span class="pill pill-warn">{ "BRONZE" }</span>
                            <strong style="font-size: 20px;">{ bronze_n }</strong>
                        </div>
                        <div class="kpi-hint" style="margin-top: 8px;">{ "Datos crudos cargados desde CSV." }</div>
                    </button>
                    <button class="medallion-cell" onclick={props.on_navigate.reform(|_| NavSection::Silver)}>
                        <div class="row-between">
                            <span class="pill pill-muted">{ "SILVER" }</span>
                            <strong style="font-size: 20px;">{ silver_n }</strong>
                        </div>
                        <div class="kpi-hint" style="margin-top: 8px;">{ "Datos depurados y validados." }</div>
                    </button>
                    <button class="medallion-cell" onclick={props.on_navigate.reform(|_| NavSection::Gold)}>
                        <div class="row-between">
                            <span class="pill pill-ok">{ "GOLD" }</span>
                            <strong style="font-size: 20px;">{ gold_n }</strong>
                        </div>
                        <div class="kpi-hint" style="margin-top: 8px;">{ "Datos listos para reportes y BI." }</div>
                    </button>
                </div>
            </div>

            <div class="card">
                <div class="card-header">
                    <span>{ "Actividad reciente (Query History)" }</span>
                    <button class="btn" style="padding: 4px 9px;" onclick={props.on_navigate.reform(|_| NavSection::History)}>{ "Ver todo" }</button>
                </div>
                { if recent.is_empty() {
                    html! {
                        <div class="card-body" style="color: var(--text-muted); font-size: 12.5px;">
                            { if *loading { "Cargando actividad..." } else { "Aún no hay consultas ejecutadas." } }
                        </div>
                    }
                } else {
                    html! {
                        <div class="table-wrap">
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        <th>{ "ID" }</th>
                                        <th>{ "Consulta SQL" }</th>
                                        <th>{ "Estado" }</th>
                                        <th>{ "Tiempo" }</th>
                                        <th>{ "Acción" }</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    { for recent.iter().map(|item| {
                                        let sql_c = item.query_text.clone();
                                        let title_c = format!("Query_{}.sql", item.id);
                                        let cb = props.on_reuse_sql.reform(move |_| (sql_c.clone(), title_c.clone()));
                                        let ok = item.status == "Success";
                                        html! {
                                            <tr>
                                                <td class="mono">{ format!("#{}", item.id) }</td>
                                                <td class="mono">{ &item.query_text }</td>
                                                <td>
                                                    <span class={if ok { "pill pill-ok" } else { "pill pill-err" }}>
                                                        { &item.status }
                                                    </span>
                                                </td>
                                                <td>{ format!("{:.2} ms", item.duration_ms) }</td>
                                                <td>
                                                    <button class="btn" style="padding: 3px 8px; font-size: 11.5px;" onclick={cb}>{ "Abrir SQL" }</button>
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
        </div>
    }
}
