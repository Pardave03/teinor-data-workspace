use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::api;
use crate::components::icons::{
    icon_bars, icon_database, icon_flow, icon_play, icon_plus, icon_table, icon_upload,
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
    let saved_count = use_state(|| 0usize);
    let loading = use_state(|| true);

    {
        let summary = summary.clone();
        let recent = recent.clone();
        let saved_count = saved_count.clone();
        let loading = loading.clone();
        let dep = props.db_tree.as_ref().map(DatabaseTreeResponse::total_tables);
        use_effect_with(dep, move |_| {
            spawn_local(async move {
                loading.set(true);
                if let Ok(s) = api::get_dashboard_summary(None).await {
                    summary.set(Some(s));
                }
                if let Ok(hist) = api::get_query_history("", "", 8).await {
                    recent.set(hist.items);
                }
                if let Ok(sq) = api::get_saved_queries().await {
                    saved_count.set(sq.len());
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

    let bronze_n = bronze_tables.len();
    let silver_n = silver_tables.len();
    let gold_n = gold_tables.len();
    let total_tables = summary
        .as_ref()
        .map(|s| s.total_tables)
        .unwrap_or(bronze_n + silver_n + gold_n);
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
        .unwrap_or("teinor.db");

    let steps: [(Html, &str, &str, String, NavSection); 4] = [
        (
            icon_upload(15),
            "1. Cargar",
            "Sube archivos CSV a Bronze",
            format!("{bronze_n} tablas bronze"),
            NavSection::Upload,
        ),
        (
            icon_flow(15),
            "2. Organizar",
            "Capas Bronze, Silver y Gold",
            format!("{total_tables} tablas totales"),
            NavSection::Pipelines,
        ),
        (
            icon_play(14),
            "3. Consultar",
            "SQL sobre SQLite",
            format!("{} guardadas", *saved_count),
            NavSection::Worksheets,
        ),
        (
            icon_bars(15),
            "4. Visualizar",
            "Dashboards e indicadores",
            format!("{gold_n} tablas gold"),
            NavSection::Dashboards,
        ),
    ];

    let layers: [(&str, &[String]); 3] = [
        ("bronze", &bronze_tables),
        ("silver", &silver_tables),
        ("gold", &gold_tables),
    ];

    html! {
        <div class="pad" style="max-width: 1180px;">
            <h2>{ "Bienvenido a TEINOR Data Workspace" }</h2>
            <p class="mut" style="margin: 0 0 14px;">{ "Sigue tus datos desde la carga hasta el dashboard." }</p>

            <div class="home-flow">
                { for steps.into_iter().enumerate().map(|(idx, (ic, title, desc, meta, nav))| {
                    let cb = props.on_navigate.reform(move |_| nav);
                    html! {
                        <>
                            <div class="card home-flow-card" onclick={cb}>
                                <div class="row" style="gap: 7px;">
                                    { ic }
                                    <b>{ title }</b>
                                </div>
                                <div class="mut" style="margin: 4px 0; font-size: 12.5px;">{ desc }</div>
                                <div style="color: var(--brand); font-weight: 500;">{ meta }</div>
                            </div>
                            { if idx < 3 {
                                html! { <span class="mut home-flow-arrow">{ "›" }</span> }
                            } else { html! {} } }
                        </>
                    }
                }) }
            </div>

            <div class="row-wrap" style="margin: 14px 0 18px; gap: 8px;">
                <button class="btn-pri" onclick={props.on_new_worksheet.reform(|_| ())}>
                    { icon_plus(14) }
                    <span>{ "Archivo SQL" }</span>
                </button>
                <button onclick={props.on_navigate.reform(|_| NavSection::Databases)}>
                    { icon_database(14) }
                    <span>{ "Ver tablas / Crear" }</span>
                </button>
                <button onclick={props.on_navigate.reform(|_| NavSection::Upload)}>
                    { icon_upload(14) }
                    <span>{ "Subir CSV" }</span>
                </button>
            </div>

            <div class="kpi-grid" style="margin-bottom: 18px;">
                <div class="kpi-card">
                    <span class="kpi-label">{ "Tablas en catálogo" }</span>
                    <span class="kpi-value">{ if *loading { "—".into() } else { format_int_commas(total_tables as i64) } }</span>
                    <span class="kpi-sub tabular">
                        { format!("{bronze_n} Bronze · {silver_n} Silver · {gold_n} Gold") }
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

            <div class="card" style="overflow-x: auto;">
                <div class="li" style="cursor: default;">
                    <b>{ "Actividad reciente" }</b>
                    <button
                        class="g"
                        style="padding: 2px 6px; font-size: 12px; color: var(--brand);"
                        onclick={props.on_navigate.reform(|_| NavSection::History)}
                    >
                        { "Ver historial" }
                    </button>
                </div>
                { if recent.is_empty() {
                    html! {
                        <div class="li" style="cursor: default;">
                            <span class="mut">
                                { if *loading { "Cargando actividad reciente…" } else { "Aún no hay consultas ejecutadas. Crea un archivo SQL para comenzar." } }
                            </span>
                        </div>
                    }
                } else {
                    html! {
                        <table>
                            <thead>
                                <tr>
                                    <th>{ "Estado" }</th>
                                    <th>{ "Consulta SQL" }</th>
                                    <th style="text-align: right;">{ "Filas" }</th>
                                    <th style="text-align: right;">{ "Tiempo" }</th>
                                    <th style="width: 72px;"></th>
                                </tr>
                            </thead>
                            <tbody>
                                { for recent.iter().map(|item| {
                                    let ok = item.status == "Success";
                                    let sql_c = item.query_text.clone();
                                    let title_c = format!("Query #{}.sql", item.id);
                                    let open_cb = props.on_open_sql.reform(move |_| (sql_c.clone(), title_c.clone()));
                                    html! {
                                        <tr class="k" onclick={open_cb.clone()}>
                                            <td style="width: 82px;">
                                                <span class={if ok { "tag ok" } else { "tag er" }}>
                                                    { if ok { "OK" } else { "Error" } }
                                                </span>
                                            </td>
                                            <td class="mono truncate" style="max-width: 380px; font-size: 12px;" title={item.query_text.clone()}>
                                                { &item.query_text }
                                            </td>
                                            <td class="num mono" style="font-size: 12px;">
                                                { format_int_commas(item.rows_returned) }
                                            </td>
                                            <td class="num mono mut" style="font-size: 12px;">
                                                { format!("{:.1} ms", item.duration_ms) }
                                            </td>
                                            <td style="text-align: right;">
                                                <button class="btn btn-sm" onclick={open_cb}>{ "Abrir" }</button>
                                            </td>
                                        </tr>
                                    }
                                }) }
                            </tbody>
                        </table>
                    }
                } }
            </div>

            <div class="card" style="margin-top: 18px;">
                <div class="li" style="cursor: default;">
                    <b>{ "Capas de datos" }</b>
                    <span class="mut mono" style="font-size: 12px;">{ format!("sqlite://{db_path}") }</span>
                </div>
                { for layers.into_iter().map(|(layer, tables)| {
                    let count = tables.len();
                    let layer_s = layer.to_string();
                    html! {
                        <div class="li" style="cursor: default; flex-wrap: wrap;">
                            <div class="row" style="gap: 10px; min-width: 140px;">
                                <span style="font-weight: 500;">{ layer }</span>
                                <span class="mut">{ format!("{count} tablas") }</span>
                            </div>
                            { if tables.is_empty() {
                                html! {
                                    <button
                                        class="g"
                                        style="padding: 2px 6px; font-size: 12px; color: var(--brand);"
                                        onclick={props.on_navigate.reform(|_| NavSection::Upload)}
                                    >
                                        { "Subir CSV" }
                                    </button>
                                }
                            } else {
                                html! {
                                    <div class="row-wrap" style="gap: 5px;">
                                        { for tables.iter().take(6).map(|tbl| {
                                            let s = layer_s.clone();
                                            let t = tbl.clone();
                                            let cb = props.on_open_table.reform(move |_| (s.clone(), t.clone()));
                                            html! {
                                                <button class="table-chip" onclick={cb} title={format!("Inspeccionar {layer}.{tbl}")}>
                                                    { icon_table(10) }
                                                    <span>{ tbl }</span>
                                                </button>
                                            }
                                        }) }
                                        { if count > 6 {
                                            html! { <span class="mut" style="font-size: 11px;">{ format!("+{} más", count - 6) }</span> }
                                        } else { html! {} } }
                                    </div>
                                }
                            } }
                        </div>
                    }
                }) }
            </div>
        </div>
    }
}
