use std::collections::BTreeSet;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::api;
use crate::components::data_grid::DataGrid;
use crate::components::icons::{
    icon_alert, icon_chevron_down, icon_chevron_right, icon_columns, icon_dashboard,
    icon_database, icon_download, icon_play, icon_refresh, icon_search, icon_table, icon_upload,
};
use crate::models::{
    format_int_commas, trigger_csv_download, DatabaseTreeResponse, TableDetailResponse,
};

#[derive(Properties, PartialEq)]
pub struct DatabasesPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub selected_table: Option<(String, String)>,
    pub on_select_table: Callback<Option<(String, String)>>,
    pub on_refresh: Callback<()>,
    pub on_open_sql: Callback<(String, String)>,
    pub on_open_dashboard: Callback<String>,
    pub on_navigate_upload: Callback<()>,
    pub on_notify: Callback<String>,
}

#[function_component(DatabasesPage)]
pub fn databases_page(props: &DatabasesPageProps) -> Html {
    let search = use_state(String::new);
    let open_schemas = use_state(|| {
        let mut s = BTreeSet::new();
        s.insert("bronze".to_string());
        s.insert("silver".to_string());
        s.insert("gold".to_string());
        s
    });
    let detail = use_state(|| None::<TableDetailResponse>);
    let loading_detail = use_state(|| false);
    let detail_error = use_state(|| None::<String>);
    let active_tab = use_state(|| "columns"); // "columns" | "preview"

    {
        let selected = props.selected_table.clone();
        let detail = detail.clone();
        let loading_detail = loading_detail.clone();
        let detail_error = detail_error.clone();
        let active_tab = active_tab.clone();
        use_effect_with(selected, move |sel| {
            if let Some((schema, table)) = sel.clone() {
                spawn_local(async move {
                    loading_detail.set(true);
                    detail_error.set(None);
                    match api::get_table_details(&schema, &table).await {
                        Ok(d) => detail.set(Some(d)),
                        Err(e) => {
                            detail.set(None);
                            detail_error.set(Some(e));
                        }
                    }
                    active_tab.set("columns");
                    loading_detail.set(false);
                });
            } else {
                detail.set(None);
                detail_error.set(None);
            }
            || ()
        });
    }

    let term = search.trim().to_lowercase();
    let all_tables = props
        .db_tree
        .as_ref()
        .map(DatabaseTreeResponse::all_qualified)
        .unwrap_or_default();

    html! {
        <div class="db-split">
            <aside class="db-tree-pane">
                <div class="panel-header">
                    <span class="panel-title">{ "Explorador de Datos" }</span>
                    <div class="row" style="gap: 2px;">
                        <button
                            class="icon-btn icon-btn-sm"
                            title="Actualizar catálogo"
                            onclick={props.on_refresh.reform(|_| ())}
                        >
                            { icon_refresh(13) }
                        </button>
                    </div>
                </div>

                <div class="tree-search">
                    <div class="search-wrap">
                        <span class="search-icon">{ icon_search(12) }</span>
                        <input
                            class="input input-sm"
                            type="text"
                            placeholder="Buscar esquemas o tablas…"
                            value={(*search).clone()}
                            oninput={{
                                let search = search.clone();
                                Callback::from(move |e: InputEvent| {
                                    if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                        search.set(el.value());
                                    }
                                })
                            }}
                        />
                    </div>
                </div>

                <div class="tree-scroll">
                    <button
                        class={if props.selected_table.is_none() { "tree-row active" } else { "tree-row" }}
                        onclick={props.on_select_table.reform(|_| None)}
                    >
                        <span style="color: var(--brand); display: flex;">{ icon_database(13) }</span>
                        <span class="mono" style="font-weight: 700; font-size: 11.5px; flex: 1;">{ "TEINOR_DB" }</span>
                        <span class="muted tabular" style="font-size: 10.5px;">{ all_tables.len() }</span>
                    </button>

                    { for ["bronze", "silver", "gold"].iter().map(|schema| {
                        let sc = (*schema).to_string();
                        let tables: Vec<String> = props
                            .db_tree
                            .as_ref()
                            .map(|t| {
                                t.tables_for(schema)
                                    .iter()
                                    .filter(|n| {
                                        term.is_empty()
                                            || n.to_lowercase().contains(&term)
                                            || schema.contains(&term)
                                    })
                                    .cloned()
                                    .collect()
                            })
                            .unwrap_or_default();
                        let is_open = open_schemas.contains(&sc) || !term.is_empty();
                        let toggle = {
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
                            <div style="margin-top: 2px;">
                                <button class="tree-row" style="padding-left: 14px;" onclick={toggle}>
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
                                            <div class="muted" style="padding: 3px 10px 4px 36px; font-size: 11px;">
                                                { "Sin tablas" }
                                            </div>
                                        }
                                    } else {
                                        html! {
                                            <>
                                                { for tables.into_iter().map(|tbl| {
                                                    let active = props
                                                        .selected_table
                                                        .as_ref()
                                                        .map(|(s, t)| s == schema && t == &tbl)
                                                        .unwrap_or(false);
                                                    let sc_c = (*schema).to_string();
                                                    let tbl_c = tbl.clone();
                                                    let select_cb = props.on_select_table.reform(move |_| Some((sc_c.clone(), tbl_c.clone())));
                                                    html! {
                                                        <button
                                                            class={if active { "tree-row active" } else { "tree-row" }}
                                                            style="padding-left: 32px;"
                                                            onclick={select_cb}
                                                        >
                                                            { icon_table(12) }
                                                            <span class="mono truncate" style="font-size: 11.5px; flex: 1;" title={tbl.clone()}>{ &tbl }</span>
                                                        </button>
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

            <section class="db-detail-pane">
                { if let Some((schema, table)) = props.selected_table.as_ref() {
                    let sql_cb = {
                        let t = table.clone();
                        props.on_open_sql.reform(move |_| {
                            (format!("SELECT *\nFROM \"{t}\"\nLIMIT 100;"), format!("{t}.sql"))
                        })
                    };
                    let dash_cb = {
                        let t = table.clone();
                        props.on_open_dashboard.reform(move |_| t.clone())
                    };
                    let export_cb = {
                        let d_opt = (*detail).clone();
                        let on_notify = props.on_notify.clone();
                        Callback::from(move |_| {
                            if let Some(d) = &d_opt {
                                let fname = format!("{}_preview.csv", d.table_name);
                                let cols: Vec<String> = d.columns.iter().map(|c| c.name.clone()).collect();
                                match trigger_csv_download(&fname, &cols, &d.preview) {
                                    Ok(_) => on_notify.emit(format!("Muestra exportada: {fname}")),
                                    Err(e) => on_notify.emit(format!("Error al exportar: {e}")),
                                }
                            }
                        })
                    };

                    html! {
                        <>
                            <div class="db-detail-header">
                                <div class="breadcrumb" style="margin-bottom: 6px; font-size: 11.5px;">
                                    <button
                                        class="btn-ghost"
                                        style="border: 0; padding: 0; color: var(--text-muted); cursor: pointer; font-size: 11.5px;"
                                        onclick={props.on_select_table.reform(|_| None)}
                                    >
                                        { "TEINOR_DB" }
                                    </button>
                                    <span class="breadcrumb-sep">{ icon_chevron_right(11) }</span>
                                    <span class={format!("badge badge-{schema}")} style="padding: 1px 6px; font-size: 10px; text-transform: uppercase;">
                                        { schema }
                                    </span>
                                    <span class="breadcrumb-sep">{ icon_chevron_right(11) }</span>
                                    <span class="mono" style="font-weight: 600; color: var(--text);">{ table }</span>
                                </div>

                                <div class="row-between" style="flex-wrap: wrap;">
                                    <div class="row-wrap" style="gap: 10px;">
                                        <span style="color: var(--brand); display: flex;">{ icon_table(18) }</span>
                                        <h1 class="page-title mono" style="font-size: 17px;">{ table }</h1>
                                        { if let Some(d) = (*detail).as_ref() {
                                            html! {
                                                <>
                                                    <span class="badge tabular">{ format!("{} filas", format_int_commas(d.row_count)) }</span>
                                                    <span class="badge tabular">{ format!("{} columnas", d.columns.len()) }</span>
                                                </>
                                            }
                                        } else { html! {} } }
                                    </div>
                                    <div class="row-wrap" style="gap: 6px;">
                                        <button
                                            class="btn btn-sm"
                                            disabled={detail.is_none()}
                                            onclick={export_cb}
                                        >
                                            { icon_download(12) }
                                            <span>{ "Exportar CSV" }</span>
                                        </button>
                                        <button class="btn btn-sm" onclick={dash_cb}>
                                            { icon_dashboard(12) }
                                            <span>{ "Dashboard" }</span>
                                        </button>
                                        <button class="btn btn-sm btn-primary" onclick={sql_cb}>
                                            { icon_play(10) }
                                            <span>{ "Consultar SQL" }</span>
                                        </button>
                                    </div>
                                </div>

                                <div class="subtabs">
                                    <button
                                        class={if *active_tab == "columns" { "subtab active" } else { "subtab" }}
                                        onclick={{
                                            let active_tab = active_tab.clone();
                                            Callback::from(move |_| active_tab.set("columns"))
                                        }}
                                    >
                                        { icon_columns(13) }
                                        <span>{ "Columnas" }</span>
                                    </button>
                                    <button
                                        class={if *active_tab == "preview" { "subtab active" } else { "subtab" }}
                                        onclick={{
                                            let active_tab = active_tab.clone();
                                            Callback::from(move |_| active_tab.set("preview"))
                                        }}
                                    >
                                        { icon_table(13) }
                                        <span>{ "Vista previa (máx. 100)" }</span>
                                    </button>
                                </div>
                            </div>

                            { if let Some(err) = (*detail_error).as_ref() {
                                html! {
                                    <div style="padding: 18px 20px;">
                                        <div class="alert alert-err">
                                            { icon_alert(15) }
                                            <span>{ err }</span>
                                        </div>
                                    </div>
                                }
                            } else if *loading_detail {
                                html! {
                                    <div class="empty-state">
                                        <div class="empty-state-title">{ "Cargando metadatos de la tabla…" }</div>
                                    </div>
                                }
                            } else if let Some(d) = (*detail).as_ref() {
                                if *active_tab == "preview" {
                                    let cols: Vec<String> = d.columns.iter().map(|c| c.name.clone()).collect();
                                    let fname = format!("{}_preview.csv", d.table_name);
                                    html! {
                                        <DataGrid
                                            columns={cols}
                                            rows={d.preview.clone()}
                                            export_filename={fname}
                                            empty_message="Esta tabla no contiene filas todavía."
                                            on_notify={Some(props.on_notify.clone())}
                                        />
                                    }
                                } else {
                                    html! {
                                        <div class="page-scroll" style="padding: 16px 20px;">
                                            <div class="card">
                                                <table class="simple-table">
                                                    <thead>
                                                        <tr>
                                                            <th style="width: 48px;">{ "#" }</th>
                                                            <th>{ "Columna" }</th>
                                                            <th>{ "Tipo SQLite" }</th>
                                                            <th style="width: 140px; text-align: right;">{ "Acción rápida" }</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        { for d.columns.iter().enumerate().map(|(i, col)| {
                                                            let tbl_c = d.table_name.clone();
                                                            let col_c = col.name.clone();
                                                            let col_sql_cb = props.on_open_sql.reform(move |_| {
                                                                (
                                                                    format!("SELECT \"{col_c}\", COUNT(*) AS total\nFROM \"{tbl_c}\"\nGROUP BY \"{col_c}\"\nORDER BY total DESC\nLIMIT 50;"),
                                                                    format!("{tbl_c}_{col_c}.sql"),
                                                                )
                                                            });
                                                            html! {
                                                                <tr>
                                                                    <td class="mono muted tabular">{ i + 1 }</td>
                                                                    <td class="mono" style="font-weight: 600;">{ &col.name }</td>
                                                                    <td><span class="badge mono" style="font-size: 10.5px;">{ &col.col_type }</span></td>
                                                                    <td style="text-align: right;">
                                                                        <button class="btn btn-sm" onclick={col_sql_cb} title="Agrupar y contar valores en SQL">
                                                                            { "Contar valores" }
                                                                        </button>
                                                                    </td>
                                                                </tr>
                                                            }
                                                        }) }
                                                    </tbody>
                                                </table>
                                            </div>
                                        </div>
                                    }
                                }
                            } else { html! {} } }
                        </>
                    }
                } else {
                    html! {
                        <div class="page-scroll">
                            <div class="page-container">
                                <div class="page-header">
                                    <div>
                                        <div class="row" style="gap: 8px;">
                                            <span style="color: var(--brand); display: flex;">{ icon_database(18) }</span>
                                            <h1 class="page-title mono">{ "TEINOR_DB" }</h1>
                                            <span class="badge">{ "SQLite" }</span>
                                        </div>
                                        <p class="page-desc">
                                            { "Catálogo organizado en capas Medallion (Bronze, Silver y Gold). Selecciona una tabla para inspeccionar su estructura o vista previa." }
                                        </p>
                                    </div>
                                    <button class="btn btn-primary" onclick={props.on_navigate_upload.reform(|_| ())}>
                                        { icon_upload(13) }
                                        <span>{ "Cargar CSV" }</span>
                                    </button>
                                </div>

                                <div class="medallion-cards-3">
                                    { for [
                                        ("bronze", "BRONZE", "Datos crudos ingresados desde CSV."),
                                        ("silver", "SILVER", "Tablas limpias y validadas."),
                                        ("gold", "GOLD", "Tablas listas para análisis y BI."),
                                    ].iter().map(|(key, label, desc)| {
                                        let count = props.db_tree.as_ref().map(|t| t.tables_for(key).len()).unwrap_or(0);
                                        html! {
                                            <div class="kpi-card">
                                                <div class="row-between">
                                                    <span class={format!("badge badge-{key}")}>{ *label }</span>
                                                    <span class="muted tabular" style="font-size: 11px;">{ format!("{count} tablas") }</span>
                                                </div>
                                                <div class="kpi-value">{ count }</div>
                                                <span class="kpi-sub">{ *desc }</span>
                                            </div>
                                        }
                                    }) }
                                </div>

                                <div class="card">
                                    <div class="card-header">
                                        <span class="card-title">{ format!("Todas las tablas ({})", all_tables.len()) }</span>
                                    </div>
                                    { if all_tables.is_empty() {
                                        html! {
                                            <div class="empty-state">
                                                { icon_database(22) }
                                                <div class="empty-state-title">{ "Aún no hay tablas registradas" }</div>
                                                <div class="empty-state-desc">
                                                    { "Sube tu primer archivo CSV desde Add Data para crear una tabla en SQLite." }
                                                </div>
                                                <button class="btn btn-sm btn-primary" onclick={props.on_navigate_upload.reform(|_| ())}>
                                                    { icon_upload(12) }
                                                    <span>{ "Ir a Add Data" }</span>
                                                </button>
                                            </div>
                                        }
                                    } else {
                                        html! {
                                            <table class="simple-table">
                                                <thead>
                                                    <tr>
                                                        <th>{ "Esquema" }</th>
                                                        <th>{ "Tabla" }</th>
                                                        <th style="text-align: right;">{ "Acciones" }</th>
                                                    </tr>
                                                </thead>
                                                <tbody>
                                                    { for all_tables.into_iter().map(|(sc, tbl)| {
                                                        let sc1 = sc.clone();
                                                        let tbl1 = tbl.clone();
                                                        let inspect_cb = props.on_select_table.reform(move |_| Some((sc1.clone(), tbl1.clone())));
                                                        let tbl2 = tbl.clone();
                                                        let sql_cb = props.on_open_sql.reform(move |_| {
                                                            (format!("SELECT *\nFROM \"{tbl2}\"\nLIMIT 100;"), format!("{tbl2}.sql"))
                                                        });
                                                        let tbl3 = tbl.clone();
                                                        let dash_cb = props.on_open_dashboard.reform(move |_| tbl3.clone());
                                                        html! {
                                                            <tr>
                                                                <td style="width: 110px;">
                                                                    <span class={format!("badge badge-{sc}")} style="text-transform: uppercase; font-size: 10px;">
                                                                        { &sc }
                                                                    </span>
                                                                </td>
                                                                <td class="mono" style="font-weight: 600;">{ &tbl }</td>
                                                                <td style="text-align: right;">
                                                                    <div class="row" style="justify-content: flex-end; gap: 5px;">
                                                                        <button class="btn btn-sm" onclick={inspect_cb}>{ "Inspeccionar" }</button>
                                                                        <button class="btn btn-sm" onclick={dash_cb}>{ "Dashboard" }</button>
                                                                        <button class="btn btn-sm btn-primary" onclick={sql_cb}>{ "SQL" }</button>
                                                                    </div>
                                                                </td>
                                                            </tr>
                                                        }
                                                    }) }
                                                </tbody>
                                            </table>
                                        }
                                    } }
                                </div>
                            </div>
                        </div>
                    }
                } }
            </section>
        </div>
    }
}
