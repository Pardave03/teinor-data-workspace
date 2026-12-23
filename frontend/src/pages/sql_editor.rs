use std::collections::{BTreeMap, BTreeSet};
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::api;
use crate::charts::{ChartKind, SvgChart};
use crate::components::data_grid::DataGrid;
use crate::components::icons::{
    icon_alert, icon_chart_bar, icon_chart_line, icon_chevron_down, icon_chevron_right, icon_copy,
    icon_database, icon_panel_left, icon_play, icon_refresh, icon_search, icon_table, icon_trash,
};
use crate::models::{
    copy_text_to_clipboard, format_int_commas, is_json_null, json_as_f64, json_cell_to_string,
    DatabaseTreeResponse, LabelValueItem, QueryExecuteResponse, TableDetailResponse, WorksheetTab,
};

#[derive(Properties, PartialEq)]
pub struct SqlEditorProps {
    pub worksheet: WorksheetTab,
    pub db_tree: Option<DatabaseTreeResponse>,
    pub on_change_sql: Callback<String>,
    pub on_open_table: Callback<(String, String)>,
    pub on_refresh_db: Callback<()>,
    pub on_notify: Callback<String>,
}

#[function_component(SqlEditorPage)]
pub fn sql_editor_page(props: &SqlEditorProps) -> Html {
    let browser_open = use_state(|| true);
    let tree_filter = use_state(String::new);
    let open_schemas = use_state(|| {
        let mut s = BTreeSet::new();
        s.insert("bronze".to_string());
        s.insert("silver".to_string());
        s.insert("gold".to_string());
        s
    });
    let expanded_tables = use_state(BTreeSet::<String>::new);
    let table_cache = use_state(BTreeMap::<String, TableDetailResponse>::new);

    let row_limit = use_state(|| 500usize);
    let running = use_state(|| false);
    let result = use_state(|| None::<QueryExecuteResponse>);
    let error = use_state(|| None::<String>);
    let result_tab = use_state(|| "table"); // "table" | "chart"
    let chart_x_idx = use_state(|| 0usize);
    let chart_y_idx = use_state(|| 1usize);
    let chart_kind = use_state(|| ChartKind::Bar);

    let trigger_run = {
        let sql_text = props.worksheet.sql.clone();
        let limit_val = *row_limit;
        let running = running.clone();
        let result = result.clone();
        let error = error.clone();
        let result_tab = result_tab.clone();
        let chart_x_idx = chart_x_idx.clone();
        let chart_y_idx = chart_y_idx.clone();
        Callback::from(move |_| {
            let trimmed = sql_text.trim().to_string();
            if trimmed.is_empty() {
                error.set(Some("Escribe una consulta SQL (SELECT o WITH) antes de ejecutar.".to_string()));
                return;
            }
            let running = running.clone();
            let result = result.clone();
            let error = error.clone();
            let result_tab = result_tab.clone();
            let chart_x_idx = chart_x_idx.clone();
            let chart_y_idx = chart_y_idx.clone();
            spawn_local(async move {
                running.set(true);
                error.set(None);
                match api::execute_query(&trimmed, limit_val).await {
                    Ok(res) => {
                        // Pick sensible default chart axes if available
                        let mut first_num = None;
                        let mut first_lbl = None;
                        for (idx, _) in res.columns.iter().enumerate() {
                            let is_num = res.rows.iter().take(20).any(|r| {
                                r.get(idx).map(|v| v.is_number()).unwrap_or(false)
                            });
                            if is_num && first_num.is_none() {
                                first_num = Some(idx);
                            } else if !is_num && first_lbl.is_none() {
                                first_lbl = Some(idx);
                            }
                        }
                        if let Some(x) = first_lbl.or(Some(0)) {
                            chart_x_idx.set(x);
                        }
                        if let Some(y) = first_num {
                            chart_y_idx.set(y);
                        }
                        result.set(Some(res));
                        result_tab.set("table");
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

    let on_keydown = {
        let trigger_run = trigger_run.clone();
        Callback::from(move |e: KeyboardEvent| {
            if (e.ctrl_key() || e.meta_key()) && e.key() == "Enter" {
                e.prevent_default();
                trigger_run.emit(());
            }
        })
    };

    let line_count = props.worksheet.sql.lines().count().max(1);
    let has_trailing_nl = props.worksheet.sql.ends_with('\n');
    let total_lines = if has_trailing_nl {
        line_count + 1
    } else {
        line_count
    };

    // Detect numeric columns in current query result for Chart mode
    let numeric_col_indices: Vec<(usize, String)> = result
        .as_ref()
        .map(|res| {
            res.columns
                .iter()
                .enumerate()
                .filter(|(idx, _)| {
                    let mut saw_val = false;
                    let mut all_num = true;
                    for row in res.rows.iter().take(50) {
                        if let Some(v) = row.get(*idx) {
                            if is_json_null(v) {
                                continue;
                            }
                            saw_val = true;
                            if json_as_f64(v).is_none() || !v.is_number() {
                                all_num = false;
                                break;
                            }
                        }
                    }
                    saw_val && all_num
                })
                .map(|(i, c)| (i, c.clone()))
                .collect()
        })
        .unwrap_or_default();

    let chart_data: Vec<LabelValueItem> = result
        .as_ref()
        .map(|res| {
            if numeric_col_indices.is_empty() {
                return Vec::new();
            }
            let x_i = (*chart_x_idx).min(res.columns.len().saturating_sub(1));
            let y_i = if numeric_col_indices.iter().any(|(i, _)| *i == *chart_y_idx) {
                *chart_y_idx
            } else {
                numeric_col_indices[0].0
            };
            res.rows
                .iter()
                .take(25)
                .filter_map(|row| {
                    let lbl = row.get(x_i).map(json_cell_to_string)?;
                    let val = row.get(y_i).and_then(json_as_f64)?;
                    Some(LabelValueItem { label: lbl, value: val })
                })
                .collect()
        })
        .unwrap_or_default();

    let filter_term = tree_filter.trim().to_lowercase();

    html! {
        <div class="sql-ide">
            { if *browser_open {
                html! {
                    <aside class="object-browser">
                        <div class="panel-header">
                            <span class="panel-title">{ "Objetos" }</span>
                            <div class="row" style="gap: 2px;">
                                <button
                                    class="icon-btn icon-btn-sm"
                                    title="Actualizar catálogo"
                                    onclick={props.on_refresh_db.reform(|_| ())}
                                >
                                    { icon_refresh(13) }
                                </button>
                                <button
                                    class="icon-btn icon-btn-sm"
                                    title="Ocultar panel de objetos"
                                    onclick={{
                                        let browser_open = browser_open.clone();
                                        Callback::from(move |_| browser_open.set(false))
                                    }}
                                >
                                    { icon_panel_left(13) }
                                </button>
                            </div>
                        </div>

                        <div class="tree-search">
                            <div class="search-wrap">
                                <span class="search-icon">{ icon_search(12) }</span>
                                <input
                                    class="input input-sm"
                                    type="text"
                                    placeholder="Filtrar tablas…"
                                    value={(*tree_filter).clone()}
                                    oninput={{
                                        let tree_filter = tree_filter.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                tree_filter.set(el.value());
                                            }
                                        })
                                    }}
                                />
                            </div>
                        </div>

                        <div class="tree-scroll">
                            { for ["bronze", "silver", "gold"].iter().map(|schema| {
                                let sc = (*schema).to_string();
                                let tables: Vec<String> = props
                                    .db_tree
                                    .as_ref()
                                    .map(|t| {
                                        t.tables_for(schema)
                                            .iter()
                                            .filter(|name| {
                                                filter_term.is_empty()
                                                    || name.to_lowercase().contains(&filter_term)
                                                    || schema.contains(&filter_term)
                                            })
                                            .cloned()
                                            .collect()
                                    })
                                    .unwrap_or_default();
                                let is_open = open_schemas.contains(&sc) || !filter_term.is_empty();
                                let toggle_sc = {
                                    let open_schemas = open_schemas.clone();
                                    let sc_c = sc.clone();
                                    Callback::from(move |_| {
                                        let mut next = (*open_schemas).clone();
                                        if next.contains(&sc_c) {
                                            next.remove(&sc_c);
                                        } else {
                                            next.insert(sc_c.clone());
                                        }
                                        open_schemas.set(next);
                                    })
                                };

                                html! {
                                    <div style="margin-bottom: 4px;">
                                        <button class="tree-row" onclick={toggle_sc}>
                                            <span class="muted">{ if is_open { icon_chevron_down(12) } else { icon_chevron_right(12) } }</span>
                                            <span class={format!("layer-dot {schema}")} />
                                            <span style="font-weight: 600; font-size: 11.5px; text-transform: uppercase; letter-spacing: 0.04em; flex: 1;">
                                                { *schema }
                                            </span>
                                            <span class="muted tabular" style="font-size: 10.5px;">{ tables.len() }</span>
                                        </button>

                                        { if is_open {
                                            if tables.is_empty() {
                                                html! {
                                                    <div class="muted" style="padding: 3px 10px 4px 28px; font-size: 11px;">
                                                        { "Sin tablas" }
                                                    </div>
                                                }
                                            } else {
                                                html! {
                                                    <>
                                                        { for tables.into_iter().map(|tbl| {
                                                            let key = format!("{schema}.{tbl}");
                                                            let is_exp = expanded_tables.contains(&key);
                                                            let cached = table_cache.get(&key).cloned();

                                                            let toggle_tbl = {
                                                                let expanded_tables = expanded_tables.clone();
                                                                let table_cache = table_cache.clone();
                                                                let key_c = key.clone();
                                                                let sc_c = (*schema).to_string();
                                                                let tbl_c = tbl.clone();
                                                                Callback::from(move |_| {
                                                                    let mut next = (*expanded_tables).clone();
                                                                    if next.contains(&key_c) {
                                                                        next.remove(&key_c);
                                                                    } else {
                                                                        next.insert(key_c.clone());
                                                                        if !table_cache.contains_key(&key_c) {
                                                                            let tc = table_cache.clone();
                                                                            let kc = key_c.clone();
                                                                            let sc2 = sc_c.clone();
                                                                            let tb2 = tbl_c.clone();
                                                                            spawn_local(async move {
                                                                                if let Ok(detail) = api::get_table_details(&sc2, &tb2).await {
                                                                                    let mut map = (*tc).clone();
                                                                                    map.insert(kc, detail);
                                                                                    tc.set(map);
                                                                                }
                                                                            });
                                                                        }
                                                                    }
                                                                    expanded_tables.set(next);
                                                                })
                                                            };

                                                            let load_select = {
                                                                let on_change = props.on_change_sql.clone();
                                                                let t = tbl.clone();
                                                                Callback::from(move |e: MouseEvent| {
                                                                    e.stop_propagation();
                                                                    on_change.emit(format!("SELECT *\nFROM \"{t}\"\nLIMIT 100;"));
                                                                })
                                                            };

                                                            let open_db = {
                                                                let on_open = props.on_open_table.clone();
                                                                let sc_c = (*schema).to_string();
                                                                let t = tbl.clone();
                                                                Callback::from(move |e: MouseEvent| {
                                                                    e.stop_propagation();
                                                                    on_open.emit((sc_c.clone(), t.clone()));
                                                                })
                                                            };

                                                            html! {
                                                                <div>
                                                                    <div class="tree-row" style="padding-left: 16px;" onclick={toggle_tbl}>
                                                                        <span class="muted">{ if is_exp { icon_chevron_down(11) } else { icon_chevron_right(11) } }</span>
                                                                        <span style="color: var(--brand); display: flex;">{ icon_table(12) }</span>
                                                                        <span class="mono truncate" style="font-size: 11.5px; flex: 1;" title={tbl.clone()}>{ &tbl }</span>
                                                                        <span class="tree-row-actions">
                                                                            <button
                                                                                class="icon-btn icon-btn-sm"
                                                                                title="Insertar SELECT * LIMIT 100"
                                                                                onclick={load_select}
                                                                            >
                                                                                { icon_play(10) }
                                                                            </button>
                                                                            <button
                                                                                class="icon-btn icon-btn-sm"
                                                                                title="Inspeccionar en Databases"
                                                                                onclick={open_db}
                                                                            >
                                                                                { icon_database(11) }
                                                                            </button>
                                                                        </span>
                                                                    </div>

                                                                    { if is_exp {
                                                                        if let Some(detail) = cached {
                                                                            html! {
                                                                                <div style="margin-bottom: 4px;">
                                                                                    { for detail.columns.iter().map(|col| {
                                                                                        let col_name = col.name.clone();
                                                                                        let cur_sql = props.worksheet.sql.clone();
                                                                                        let on_change = props.on_change_sql.clone();
                                                                                        let on_notify = props.on_notify.clone();
                                                                                        let insert_cb = Callback::from(move |_| {
                                                                                            let sep = if cur_sql.is_empty() || cur_sql.ends_with(' ') || cur_sql.ends_with('\n') { "" } else { " " };
                                                                                            on_change.emit(format!("{cur_sql}{sep}\"{col_name}\""));
                                                                                            on_notify.emit(format!("Columna \"{col_name}\" insertada."));
                                                                                        });
                                                                                        html! {
                                                                                            <button
                                                                                                class="tree-col-row"
                                                                                                onclick={insert_cb}
                                                                                                title="Click para insertar nombre de columna"
                                                                                            >
                                                                                                <span class="mono truncate">{ &col.name }</span>
                                                                                                <span class="tree-col-type">{ &col.col_type }</span>
                                                                                            </button>
                                                                                        }
                                                                                    }) }
                                                                                </div>
                                                                            }
                                                                        } else {
                                                                            html! {
                                                                                <div class="muted" style="padding: 2px 10px 4px 38px; font-size: 10.5px;">
                                                                                    { "Cargando columnas…" }
                                                                                </div>
                                                                            }
                                                                        }
                                                                    } else { html! {} } }
                                                                </div>
                                                            }
                                                        }) }
                                                    </>
                                                }
                                            }
                                        } else { html! {} } }
                                    </div>
                                }
                            }) }
                        </div>
                    </aside>
                }
            } else { html! {} } }

            <section class="sql-main">
                <div class="sql-toolbar">
                    <div class="row" style="gap: 8px; min-width: 0;">
                        { if !*browser_open {
                            html! {
                                <button
                                    class="btn btn-sm"
                                    title="Mostrar panel de objetos"
                                    onclick={{
                                        let browser_open = browser_open.clone();
                                        Callback::from(move |_| browser_open.set(true))
                                    }}
                                >
                                    { icon_panel_left(13) }
                                    <span>{ "Objetos" }</span>
                                </button>
                            }
                        } else { html! {} } }
                        <span class="badge mono" style="font-size: 11px;">
                            { icon_database(11) }
                            <span>{ "teinor.db" }</span>
                        </span>
                        <span class="badge badge-brand" style="font-size: 10.5px;">
                            { "Solo lectura · SELECT / WITH" }
                        </span>
                    </div>

                    <div class="row" style="gap: 6px; flex-shrink: 0;">
                        <select
                            class="select select-sm mono"
                            title="Límite máximo de filas"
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
                            <option value="100">{ "Límite 100" }</option>
                            <option value="500">{ "Límite 500" }</option>
                            <option value="1000">{ "Límite 1,000" }</option>
                            <option value="5000">{ "Límite 5,000" }</option>
                        </select>

                        <button
                            class="icon-btn"
                            title="Copiar SQL"
                            onclick={{
                                let sql = props.worksheet.sql.clone();
                                let on_notify = props.on_notify.clone();
                                Callback::from(move |_| {
                                    copy_text_to_clipboard(&sql);
                                    on_notify.emit("SQL copiado al portapapeles.".to_string());
                                })
                            }}
                        >
                            { icon_copy(14) }
                        </button>

                        <button
                            class="icon-btn"
                            title="Limpiar editor"
                            onclick={{
                                let on_change = props.on_change_sql.clone();
                                Callback::from(move |_| on_change.emit(String::new()))
                            }}
                        >
                            { icon_trash(14) }
                        </button>

                        <button
                            class="btn btn-primary"
                            disabled={*running}
                            onclick={trigger_run.reform(|_| ())}
                            title="Ejecutar consulta (Ctrl+Enter)"
                        >
                            { icon_play(11) }
                            <span>{ if *running { "Ejecutando…" } else { "Ejecutar" } }</span>
                        </button>
                    </div>
                </div>

                <div class="sql-editor-pane">
                    <div class="sql-gutter" aria-hidden="true">
                        { for (1..=total_lines).map(|n| html! { <div>{ n }</div> }) }
                    </div>
                    <textarea
                        class="sql-input"
                        spellcheck="false"
                        placeholder="Escribe una consulta SQL de solo lectura (SELECT o WITH)… Presiona Ctrl+Enter para ejecutar."
                        value={props.worksheet.sql.clone()}
                        oninput={{
                            let on_change = props.on_change_sql.clone();
                            Callback::from(move |e: InputEvent| {
                                if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() {
                                    on_change.emit(el.value());
                                }
                            })
                        }}
                        onkeydown={on_keydown}
                    />
                </div>

                <div class="sql-results-pane">
                    <div class="results-header">
                        <div class="row" style="gap: 10px;">
                            <div class="segmented">
                                <button
                                    class={if *result_tab == "table" { "seg-btn active" } else { "seg-btn" }}
                                    onclick={{
                                        let result_tab = result_tab.clone();
                                        Callback::from(move |_| result_tab.set("table"))
                                    }}
                                >
                                    { icon_table(12) }
                                    <span>{ "Resultados" }</span>
                                </button>
                                <button
                                    class={if *result_tab == "chart" { "seg-btn active" } else { "seg-btn" }}
                                    disabled={result.is_none()}
                                    onclick={{
                                        let result_tab = result_tab.clone();
                                        Callback::from(move |_| result_tab.set("chart"))
                                    }}
                                >
                                    { icon_chart_bar(12) }
                                    <span>{ "Gráfico" }</span>
                                </button>
                            </div>

                            { if let Some(res) = (*result).as_ref() {
                                html! {
                                    <div class="row" style="gap: 8px; font-size: 11.5px;">
                                        <span class="badge badge-ok">
                                            <span class="status-dot ok" style="box-shadow: none;" />
                                            <span>{ "Success" }</span>
                                        </span>
                                        <span class="muted tabular">{ format!("{} filas", format_int_commas(res.row_count as i64)) }</span>
                                        <span class="muted tabular">{ format!("{:.2} ms", res.duration_ms) }</span>
                                        <span class="muted mono">{ format!("#{}", res.id) }</span>
                                    </div>
                                }
                            } else if error.is_some() {
                                html! {
                                    <span class="badge badge-err">
                                        <span class="status-dot err" style="box-shadow: none;" />
                                        <span>{ "Error SQL" }</span>
                                    </span>
                                }
                            } else { html! {} } }
                        </div>

                        <span class="muted" style="font-size: 11px;">{ "Atajo: Ctrl + Enter" }</span>
                    </div>

                    { if let Some(err) = (*error).as_ref() {
                        html! {
                            <div style="padding: 16px;">
                                <div class="alert alert-err">
                                    { icon_alert(15) }
                                    <div style="min-width: 0;">
                                        <div style="font-weight: 600; margin-bottom: 2px;">{ "No se pudo ejecutar la consulta" }</div>
                                        <div class="mono" style="font-size: 11.5px; word-break: break-word;">{ err }</div>
                                    </div>
                                </div>
                            </div>
                        }
                    } else if let Some(res) = (*result).as_ref() {
                        if *result_tab == "chart" {
                            html! {
                                <div style="flex: 1; overflow-y: auto; padding: 14px 16px; display: flex; flex-direction: column; gap: 12px;">
                                    { if numeric_col_indices.is_empty() {
                                        html! {
                                            <div class="empty-state">
                                                { icon_chart_bar(22) }
                                                <div class="empty-state-title">{ "Sin columnas numéricas" }</div>
                                                <div class="empty-state-desc">
                                                    { "Incluye al menos una columna numérica en tu SELECT para visualizar los resultados como gráfico." }
                                                </div>
                                            </div>
                                        }
                                    } else {
                                        html! {
                                            <>
                                                <div class="row-wrap" style="gap: 10px;">
                                                    <div class="row" style="gap: 6px;">
                                                        <span class="muted" style="font-size: 11.5px; font-weight: 600;">{ "Eje X:" }</span>
                                                        <select
                                                            class="select select-sm mono"
                                                            value={chart_x_idx.to_string()}
                                                            onchange={{
                                                                let chart_x_idx = chart_x_idx.clone();
                                                                Callback::from(move |e: Event| {
                                                                    if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                                        if let Ok(i) = el.value().parse::<usize>() {
                                                                            chart_x_idx.set(i);
                                                                        }
                                                                    }
                                                                })
                                                            }}
                                                        >
                                                            { for res.columns.iter().enumerate().map(|(i, c)| {
                                                                html! { <option value={i.to_string()}>{ c }</option> }
                                                            }) }
                                                        </select>
                                                    </div>

                                                    <div class="row" style="gap: 6px;">
                                                        <span class="muted" style="font-size: 11.5px; font-weight: 600;">{ "Valor Y:" }</span>
                                                        <select
                                                            class="select select-sm mono"
                                                            value={chart_y_idx.to_string()}
                                                            onchange={{
                                                                let chart_y_idx = chart_y_idx.clone();
                                                                Callback::from(move |e: Event| {
                                                                    if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                                        if let Ok(i) = el.value().parse::<usize>() {
                                                                            chart_y_idx.set(i);
                                                                        }
                                                                    }
                                                                })
                                                            }}
                                                        >
                                                            { for numeric_col_indices.iter().map(|(i, c)| {
                                                                html! { <option value={i.to_string()}>{ c }</option> }
                                                            }) }
                                                        </select>
                                                    </div>

                                                    <div class="segmented">
                                                        <button
                                                            class={if *chart_kind == ChartKind::Bar { "seg-btn active" } else { "seg-btn" }}
                                                            onclick={{
                                                                let ck = chart_kind.clone();
                                                                Callback::from(move |_| ck.set(ChartKind::Bar))
                                                            }}
                                                        >
                                                            { icon_chart_bar(12) }
                                                            <span>{ "Barras" }</span>
                                                        </button>
                                                        <button
                                                            class={if *chart_kind == ChartKind::Line { "seg-btn active" } else { "seg-btn" }}
                                                            onclick={{
                                                                let ck = chart_kind.clone();
                                                                Callback::from(move |_| ck.set(ChartKind::Line))
                                                            }}
                                                        >
                                                            { icon_chart_line(12) }
                                                            <span>{ "Línea" }</span>
                                                        </button>
                                                    </div>
                                                </div>

                                                <div class="card">
                                                    <div class="card-body">
                                                        <SvgChart
                                                            title="Resultado SQL"
                                                            data={chart_data}
                                                            kind={*chart_kind}
                                                            bare={true}
                                                        />
                                                    </div>
                                                </div>
                                            </>
                                        }
                                    } }
                                </div>
                            }
                        } else {
                            let export_name = format!("query_{}.csv", res.id);
                            html! {
                                <DataGrid
                                    columns={res.columns.clone()}
                                    rows={res.rows.clone()}
                                    export_filename={export_name}
                                    empty_message="La consulta se ejecutó correctamente pero no devolvió filas."
                                    on_notify={Some(props.on_notify.clone())}
                                />
                            }
                        }
                    } else {
                        html! {
                            <div class="results-empty">
                                { icon_table(22) }
                                <div class="empty-state-title">{ "Listo para consultar" }</div>
                                <div class="empty-state-desc">
                                    { "Escribe un SELECT o WITH arriba y presiona Ejecutar (Ctrl+Enter). Las tablas disponibles están en el panel izquierdo." }
                                </div>
                            </div>
                        }
                    } }
                </div>
            </section>
        </div>
    }
}
