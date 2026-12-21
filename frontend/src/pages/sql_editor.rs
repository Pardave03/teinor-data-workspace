use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::api;
use crate::charts::SvgChart;
use crate::models::{
    json_cell_to_string, DatabaseTreeResponse, LabelValueItem, QueryExecuteResponse,
    QueryExplainResponse,
};

#[derive(Properties, PartialEq)]
pub struct SqlEditorProps {
    pub title: String,
    pub sql: String,
    pub schema_context: String,
    pub active_role: String,
    pub db_tree: Option<DatabaseTreeResponse>,
    pub on_change_sql: Callback<String>,
    pub on_change_schema: Callback<String>,
    pub on_save_query: Callback<(String, String)>,
    pub on_refresh_db: Callback<()>,
    pub on_open_diagram: Callback<()>,
}

#[function_component(SqlEditorPage)]
pub fn sql_editor_page(props: &SqlEditorProps) -> Html {
    let result = use_state(|| None::<QueryExecuteResponse>);
    let profile = use_state(|| None::<QueryExplainResponse>);
    let error = use_state(|| None::<String>);
    let running = use_state(|| false);
    let view_mode = use_state(|| "table");
    let row_limit = use_state(|| 500usize);

    let on_input = {
        let on_change = props.on_change_sql.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() {
                on_change.emit(el.value());
            }
        })
    };

    let run_query = {
        let sql = props.sql.clone();
        let schema_ctx = props.schema_context.clone();
        let role = props.active_role.clone();
        let limit_val = *row_limit;
        let result = result.clone();
        let profile = profile.clone();
        let error = error.clone();
        let running = running.clone();
        let view_mode = view_mode.clone();
        let on_refresh_db = props.on_refresh_db.clone();
        Callback::from(move |_| {
            let sql_text = sql.clone();
            let schema_ctx = schema_ctx.clone();
            let role = role.clone();
            let result = result.clone();
            let profile = profile.clone();
            let error = error.clone();
            let running = running.clone();
            let view_mode = view_mode.clone();
            let on_refresh_db = on_refresh_db.clone();
            spawn_local(async move {
                running.set(true);
                error.set(None);
                match api::execute_query(&sql_text, limit_val, &schema_ctx, &role).await {
                    Ok(res) => {
                        let is_write = res.columns.first().map(String::as_str) == Some("operacion");
                        result.set(Some(res));
                        view_mode.set("table");
                        if is_write {
                            profile.set(None);
                            on_refresh_db.emit(());
                        } else if let Ok(exp) = api::explain_query(&sql_text, &schema_ctx, &role).await {
                            profile.set(Some(exp));
                        }
                    }
                    Err(err) => {
                        result.set(None);
                        error.set(Some(err));
                    }
                }
                running.set(false);
            });
        })
    };

    let run_profile_only = {
        let sql = props.sql.clone();
        let schema_ctx = props.schema_context.clone();
        let role = props.active_role.clone();
        let profile = profile.clone();
        let error = error.clone();
        let view_mode = view_mode.clone();
        Callback::from(move |_| {
            let sql_text = sql.clone();
            let schema_ctx = schema_ctx.clone();
            let role = role.clone();
            let profile = profile.clone();
            let error = error.clone();
            let view_mode = view_mode.clone();
            spawn_local(async move {
                error.set(None);
                match api::explain_query(&sql_text, &schema_ctx, &role).await {
                    Ok(exp) => {
                        profile.set(Some(exp));
                        view_mode.set("profile");
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        })
    };

    let schema_tables: Vec<String> = props
        .db_tree
        .as_ref()
        .map(|t| t.tables_for(&props.schema_context).to_vec())
        .unwrap_or_default();

    let can_write = matches!(props.active_role.as_str(), "ACCOUNTADMIN" | "DATA_ENGINEER");

    let chart_data: Vec<LabelValueItem> = result
        .as_ref()
        .map(|res| {
            if res.columns.len() < 2 || res.columns.first().map(String::as_str) == Some("operacion") {
                return Vec::new();
            }
            res.rows
                .iter()
                .take(15)
                .filter_map(|row| {
                    let lbl = row.first().map(json_cell_to_string)?;
                    let val = row.get(1).and_then(|v| {
                        v.as_f64()
                            .or_else(|| v.as_i64().map(|i| i as f64))
                            .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
                    })?;
                    Some(LabelValueItem { label: lbl, value: val })
                })
                .collect()
        })
        .unwrap_or_default();

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ &props.title }</h1>
                        <span class={if can_write { "pill pill-ok" } else { "pill pill-muted" }}>
                            { if can_write { "SELECT / CREATE / INSERT / UPDATE / DELETE" } else { "Solo lectura · SELECT / WITH" } }
                        </span>
                    </div>
                    <p class="page-desc">
                        { "Cada pestaña SQL conserva su propio contexto de base de datos y esquema (afecta realmente la resolución de tablas y la creación con CREATE TABLE)." }
                    </p>
                </div>
                <div class="row-gap">
                    <button
                        class="btn"
                        onclick={{
                            let on_save = props.on_save_query.clone();
                            let sql = props.sql.clone();
                            let title = props.title.clone();
                            Callback::from(move |_| on_save.emit((sql.clone(), title.clone())))
                        }}
                    >
                        { "★ Guardar en SQLite" }
                    </button>
                    <button class="btn" onclick={run_profile_only}>{ "Query Profile" }</button>
                    <button class="btn btn-soft" onclick={props.on_open_diagram.reform(|_| ())}>{ "❖ Ver Diagrama" }</button>
                    <button class="btn btn-primary" disabled={*running} onclick={run_query}>
                        { if *running { "Ejecutando..." } else { "▶ Ejecutar SQL" } }
                    </button>
                </div>
            </div>

            // Barra real de Contexto de la pestaña SQL (Base + Esquema + Límite + Rol)
            <div class="card">
                <div class="card-body row-between" style="padding: 10px 14px;">
                    <div class="row-gap" style="gap: 12px;">
                        <div class="row-gap" style="gap: 6px;">
                            <span style="font-size: 11px; color: var(--text-muted); font-weight: 700;">{ "BASE:" }</span>
                            <span class="pill pill-muted mono">{ "teinor_rust.db (SQLite)" }</span>
                        </div>

                        <div class="row-gap" style="gap: 6px;">
                            <span style="font-size: 11px; color: var(--text-muted); font-weight: 700;">{ "ESQUEMA:" }</span>
                            <select
                                class="select mono"
                                style="width: 132px; padding: 4px 8px; font-size: 12px;"
                                value={props.schema_context.clone()}
                                onchange={{
                                    let on_change_schema = props.on_change_schema.clone();
                                    Callback::from(move |e: Event| {
                                        if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                            on_change_schema.emit(el.value());
                                        }
                                    })
                                }}
                            >
                                <option value="bronze">{ "bronze" }</option>
                                <option value="silver">{ "silver" }</option>
                                <option value="gold">{ "gold" }</option>
                            </select>
                        </div>

                        <div class="row-gap" style="gap: 6px;">
                            <span style="font-size: 11px; color: var(--text-muted); font-weight: 700;">{ "LÍMITE:" }</span>
                            <select
                                class="select mono"
                                style="width: 96px; padding: 4px 8px; font-size: 12px;"
                                value={row_limit.to_string()}
                                onchange={{
                                    let row_limit = row_limit.clone();
                                    Callback::from(move |e: Event| {
                                        if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                            if let Ok(n) = el.value().parse::<usize>() {
                                                row_limit.set(n);
                                            }
                                        }
                                    })
                                }}
                            >
                                <option value="100">{ "100" }</option>
                                <option value="500">{ "500" }</option>
                                <option value="1000">{ "1000" }</option>
                            </select>
                        </div>
                    </div>

                    <div class="row-gap" style="gap: 6px;">
                        <span style="font-size: 11px; color: var(--text-muted); font-weight: 700;">{ "ROL:" }</span>
                        <span class="pill pill-brand mono">{ &props.active_role }</span>
                    </div>
                </div>
            </div>

            // Tablas disponibles dentro del esquema seleccionado
            <div class="row-gap">
                <span style="font-size: 11.5px; color: var(--text-muted); font-weight: 600;">
                    { format!("Tablas en {} ({}):", props.schema_context, schema_tables.len()) }
                </span>
                { if schema_tables.is_empty() {
                    html! {
                        <span class="kpi-hint">
                            { format!("Sin tablas en '{}'. Crea una aquí con CREATE TABLE o cambia el esquema arriba.", props.schema_context) }
                        </span>
                    }
                } else {
                    html! {
                        <>
                            { for schema_tables.into_iter().map(|tbl| {
                                let q = format!("SELECT *\nFROM {tbl}\nLIMIT 25;");
                                let cb = props.on_change_sql.reform(move |_| q.clone());
                                html! {
                                    <button class="btn" style="padding: 4px 10px; font-size: 11.5px;" onclick={cb} title="Cargar SELECT sobre esta tabla">
                                        <span class="mono">{ tbl }</span>
                                    </button>
                                }
                            }) }
                        </>
                    }
                } }
                <span class="kpi-hint" style="margin-left: auto;">
                    { "Tip: para consultar otra capa sin cambiar esquema usa bronze.tabla, silver.tabla o gold.tabla." }
                </span>
            </div>

            <textarea
                class="sql-textarea"
                value={props.sql.clone()}
                oninput={on_input}
                placeholder={format!("Escribe SQL en teinor_rust.db.{} (ej: SELECT * FROM ... o CREATE TABLE nueva (id INTEGER, nombre TEXT);)", props.schema_context)}
            />

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            { if result.is_some() || profile.is_some() {
                html! {
                    <div class="card">
                        <div class="card-header">
                            <div class="row-gap">
                                { if let Some(res) = (*result).as_ref() {
                                    html! {
                                        <>
                                            <span>{ format!("{} fila(s)", res.row_count) }</span>
                                            <span class="pill pill-ok">{ format!("{:.2} ms", res.duration_ms) }</span>
                                            <span class="pill pill-brand mono">{ format!("{}.{}", res.database, res.schema_context) }</span>
                                            <span class="pill pill-muted">{ format!("ID #{}", res.id) }</span>
                                        </>
                                    }
                                } else {
                                    html! { <span>{ "Query Profile (EXPLAIN QUERY PLAN)" }</span> }
                                } }
                            </div>
                            <div class="row-gap" style="gap: 4px;">
                                { if result.is_some() {
                                    let vm = view_mode.clone();
                                    html! {
                                        <button class={if *view_mode == "table" { "btn btn-soft" } else { "btn" }} style="padding: 4px 9px; font-size: 11.5px;" onclick={Callback::from(move |_| vm.set("table"))}>{ "Tabla" }</button>
                                    }
                                } else { html! {} } }
                                { if !chart_data.is_empty() {
                                    let vm = view_mode.clone();
                                    html! {
                                        <button class={if *view_mode == "chart" { "btn btn-soft" } else { "btn" }} style="padding: 4px 9px; font-size: 11.5px;" onclick={Callback::from(move |_| vm.set("chart"))}>{ "Gráfico SVG" }</button>
                                    }
                                } else { html! {} } }
                                { if profile.is_some() {
                                    let vm = view_mode.clone();
                                    html! {
                                        <button class={if *view_mode == "profile" { "btn btn-soft" } else { "btn" }} style="padding: 4px 9px; font-size: 11.5px;" onclick={Callback::from(move |_| vm.set("profile"))}>{ "Query Profile" }</button>
                                    }
                                } else { html! {} } }
                            </div>
                        </div>

                        { if *view_mode == "profile" {
                            if let Some(exp) = (*profile).as_ref() {
                                html! {
                                    <div class="card-body" style="display: flex; flex-direction: column; gap: 8px;">
                                        <div class="kpi-hint">{ "Plan de ejecución real devuelto por SQLite (EXPLAIN QUERY PLAN):" }</div>
                                        { for exp.steps.iter().map(|s| html! {
                                            <div style="padding: 9px 12px; border: 1px solid var(--border); border-radius: 8px; background: var(--bg-subtle);" class="mono">
                                                <span class="pill pill-brand" style="margin-right: 8px;">{ format!("Paso {}", s.id) }</span>
                                                <span>{ &s.detail }</span>
                                            </div>
                                        }) }
                                    </div>
                                }
                            } else { html! {} }
                        } else if *view_mode == "chart" && !chart_data.is_empty() {
                            html! {
                                <div class="card-body">
                                    <SvgChart title="Gráfico de resultado SQL" data={chart_data} />
                                </div>
                            }
                        } else if let Some(res) = (*result).as_ref() {
                            html! {
                                <div class="table-wrap">
                                    <table class="data-table">
                                        <thead>
                                            <tr>{ for res.columns.iter().map(|c| html! { <th>{ c }</th> }) }</tr>
                                        </thead>
                                        <tbody>
                                            { for res.rows.iter().map(|row| html! {
                                                <tr>{ for row.iter().map(|cell| html! { <td class="mono">{ json_cell_to_string(cell) }</td> }) }</tr>
                                            }) }
                                        </tbody>
                                    </table>
                                </div>
                            }
                        } else { html! {} } }
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}
