use std::collections::{BTreeMap, BTreeSet};
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::api;
use crate::components::data_grid::DataGrid;
use crate::components::icons::{
    icon_alert, icon_check, icon_chevron_down, icon_chevron_right, icon_close, icon_columns,
    icon_dashboard, icon_database, icon_download, icon_edit, icon_play, icon_plus, icon_refresh,
    icon_search, icon_table, icon_upload,
};
use crate::models::{
    format_int_commas, is_valid_identifier, trigger_csv_download, CatalogEntry, ColumnInfo,
    DatabaseTreeResponse, TableDetailResponse,
};

#[derive(Properties, PartialEq)]
pub struct DatabasesPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub selected_table: Option<(String, String)>,
    pub hide_sidebar: bool,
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
    let active_tab = use_state(|| "columns"); // "columns" | "preview" | "catalog"

    // Catalog metadata map (table_name lowercase -> CatalogEntry)
    let catalog_map = use_state(BTreeMap::<String, CatalogEntry>::new);
    let catalog_tick = use_state(|| 0u32);
    let edit_desc = use_state(String::new);
    let edit_owner = use_state(|| "ACCOUNTADMIN".to_string());
    let saving_meta = use_state(|| false);
    let meta_err = use_state(|| None::<String>);

    // Create Table modal state
    let create_open = use_state(|| false);
    let new_schema = use_state(|| "bronze".to_string());
    let new_table = use_state(String::new);
    let new_desc = use_state(String::new);
    let new_cols = use_state(|| {
        vec![
            ColumnInfo { name: "id".to_string(), col_type: "INTEGER".to_string() },
            ColumnInfo { name: "nombre".to_string(), col_type: "TEXT".to_string() },
            ColumnInfo { name: "monto".to_string(), col_type: "REAL".to_string() },
        ]
    });
    let creating = use_state(|| false);
    let create_err = use_state(|| None::<String>);

    {
        let tick = *catalog_tick;
        let tree_count = props.db_tree.as_ref().map(DatabaseTreeResponse::total_tables);
        let catalog_map = catalog_map.clone();
        use_effect_with((tick, tree_count), move |_| {
            spawn_local(async move {
                if let Ok(list) = api::get_catalog().await {
                    let mut map = BTreeMap::new();
                    for entry in list {
                        map.insert(entry.table_name.to_lowercase(), entry);
                    }
                    catalog_map.set(map);
                }
            });
            || ()
        });
    }

    {
        let selected = props.selected_table.clone();
        let detail = detail.clone();
        let loading_detail = loading_detail.clone();
        let detail_error = detail_error.clone();
        let active_tab = active_tab.clone();
        let meta_err = meta_err.clone();
        use_effect_with(selected, move |sel| {
            meta_err.set(None);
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

    // Sync editable catalog inputs whenever selected table or catalog_map updates
    {
        let sel = props.selected_table.clone();
        let cmap = (*catalog_map).clone();
        let edit_desc = edit_desc.clone();
        let edit_owner = edit_owner.clone();
        use_effect_with((sel, cmap), move |(sel_opt, map)| {
            if let Some((_, tbl)) = sel_opt {
                if let Some(entry) = map.get(&tbl.to_lowercase()) {
                    edit_desc.set(entry.description.clone());
                    edit_owner.set(if entry.owner.trim().is_empty() {
                        "ACCOUNTADMIN".to_string()
                    } else {
                        entry.owner.clone()
                    });
                } else {
                    edit_desc.set(String::new());
                    edit_owner.set("ACCOUNTADMIN".to_string());
                }
            }
            || ()
        });
    }

    let on_create_submit = {
        let new_schema = new_schema.clone();
        let new_table = new_table.clone();
        let new_desc = new_desc.clone();
        let new_cols = new_cols.clone();
        let creating = creating.clone();
        let create_err = create_err.clone();
        let create_open = create_open.clone();
        let catalog_tick = catalog_tick.clone();
        let on_refresh = props.on_refresh.clone();
        let on_select_table = props.on_select_table.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let sc = (*new_schema).clone();
            let tb = new_table.trim().to_lowercase();
            let ds = new_desc.trim().to_string();
            if !is_valid_identifier(&tb) {
                create_err.set(Some(
                    "Nombre de tabla inválido (usa letras, números y '_', empezando con letra o '_').".to_string(),
                ));
                return;
            }
            let cols: Vec<ColumnInfo> = (*new_cols)
                .iter()
                .filter(|c| !c.name.trim().is_empty())
                .cloned()
                .collect();
            if cols.is_empty() {
                create_err.set(Some("Agrega al menos una columna.".to_string()));
                return;
            }
            let creating = creating.clone();
            let create_err = create_err.clone();
            let create_open = create_open.clone();
            let catalog_tick = catalog_tick.clone();
            let new_table_clear = new_table.clone();
            let new_desc_clear = new_desc.clone();
            let on_refresh = on_refresh.clone();
            let on_select_table = on_select_table.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                creating.set(true);
                create_err.set(None);
                match api::create_table(&sc, &tb, &ds, cols).await {
                    Ok(res) => {
                        new_table_clear.set(String::new());
                        new_desc_clear.set(String::new());
                        create_open.set(false);
                        on_refresh.emit(());
                        catalog_tick.set(*catalog_tick + 1);
                        on_notify.emit(format!("Tabla {}.{} creada.", res.schema_name, res.table_name));
                        on_select_table.emit(Some((res.schema_name, res.table_name)));
                    }
                    Err(err) => create_err.set(Some(err)),
                }
                creating.set(false);
            });
        })
    };

    let on_save_metadata = {
        let selected = props.selected_table.clone();
        let edit_desc = edit_desc.clone();
        let edit_owner = edit_owner.clone();
        let saving_meta = saving_meta.clone();
        let meta_err = meta_err.clone();
        let catalog_tick = catalog_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some((_, tbl)) = selected.clone() else { return };
            let desc = edit_desc.trim().to_string();
            let owner = edit_owner.trim().to_string();
            if owner.is_empty() {
                meta_err.set(Some("El propietario (owner) no puede estar vacío.".to_string()));
                return;
            }
            let saving_meta = saving_meta.clone();
            let meta_err = meta_err.clone();
            let catalog_tick = catalog_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                saving_meta.set(true);
                meta_err.set(None);
                match api::update_catalog(&tbl, &desc, &owner).await {
                    Ok(_) => {
                        catalog_tick.set(*catalog_tick + 1);
                        on_notify.emit(format!("Metadatos actualizados para {tbl}."));
                    }
                    Err(err) => meta_err.set(Some(err)),
                }
                saving_meta.set(false);
            });
        })
    };

    let term = search.trim().to_lowercase();
    let all_tables = props
        .db_tree
        .as_ref()
        .map(DatabaseTreeResponse::all_qualified)
        .unwrap_or_default();

    html! {
        <div class="db-split">
            { if !props.hide_sidebar {
                html! {
                    <aside class="db-tree-pane">
                <div class="panel-header">
                    <span class="panel-title">{ "Explorador de Datos" }</span>
                    <div class="row" style="gap: 2px;">
                        <button
                            class="icon-btn icon-btn-sm"
                            title="Nueva tabla"
                            onclick={{
                                let create_open = create_open.clone();
                                let create_err = create_err.clone();
                                Callback::from(move |_| {
                                    create_err.set(None);
                                    create_open.set(true);
                                })
                            }}
                        >
                            { icon_plus(13) }
                        </button>
                        <button
                            class="icon-btn icon-btn-sm"
                            title="Actualizar catálogo"
                            onclick={{
                                let on_refresh = props.on_refresh.clone();
                                let catalog_tick = catalog_tick.clone();
                                Callback::from(move |_| {
                                    on_refresh.emit(());
                                    catalog_tick.set(*catalog_tick + 1);
                                })
                            }}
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
                }
            } else { html! {} } }

            <section class="db-detail-pane">
                { if let Some((schema, table)) = props.selected_table.as_ref() {
                    let cat_entry = catalog_map.get(&table.to_lowercase());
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
                                        { if let Some(c) = cat_entry {
                                            if !c.owner.is_empty() {
                                                html! { <span class="badge badge-brand mono">{ format!("Owner: {}", c.owner) }</span> }
                                            } else { html! {} }
                                        } else { html! {} } }
                                    </div>
                                    <div class="row-wrap" style="gap: 6px;">
                                        { if props.hide_sidebar {
                                            html! {
                                                <button
                                                    class="btn btn-sm"
                                                    onclick={{
                                                        let create_open = create_open.clone();
                                                        let create_err = create_err.clone();
                                                        Callback::from(move |_| {
                                                            create_err.set(None);
                                                            create_open.set(true);
                                                        })
                                                    }}
                                                >
                                                    { icon_plus(12) }
                                                    <span>{ "Nueva tabla" }</span>
                                                </button>
                                            }
                                        } else { html! {} } }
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

                                { if let Some(c) = cat_entry {
                                    if !c.description.trim().is_empty() {
                                        html! {
                                            <p class="page-desc" style="margin-top: 6px;">{ &c.description }</p>
                                        }
                                    } else { html! {} }
                                } else { html! {} } }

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
                                    <button
                                        class={if *active_tab == "catalog" { "subtab active" } else { "subtab" }}
                                        onclick={{
                                            let active_tab = active_tab.clone();
                                            Callback::from(move |_| active_tab.set("catalog"))
                                        }}
                                    >
                                        { icon_edit(13) }
                                        <span>{ "Catálogo y metadatos" }</span>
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
                                } else if *active_tab == "catalog" {
                                    html! {
                                        <div class="page-scroll" style="padding: 16px 20px;">
                                            <form class="card" style="max-width: 640px;" onsubmit={on_save_metadata}>
                                                <div class="card-header">
                                                    <span class="card-title">
                                                        { icon_edit(14) }
                                                        <span>{ "Documentación de la tabla (Catálogo SQLite)" }</span>
                                                    </span>
                                                    <span class="badge mono">{ "PUT /api/catalog" }</span>
                                                </div>
                                                <div class="card-body stack">
                                                    { if let Some(err) = (*meta_err).as_ref() {
                                                        html! {
                                                            <div class="alert alert-err">
                                                                { icon_alert(14) }
                                                                <span>{ err }</span>
                                                            </div>
                                                        }
                                                    } else { html! {} } }

                                                    <div>
                                                        <label class="field-label">{ "Propietario (Owner)" }</label>
                                                        <input
                                                            class="input input-full mono"
                                                            type="text"
                                                            required=true
                                                            value={(*edit_owner).clone()}
                                                            oninput={{
                                                                let s = edit_owner.clone();
                                                                Callback::from(move |e: InputEvent| {
                                                                    if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                                        s.set(el.value());
                                                                    }
                                                                })
                                                            }}
                                                        />
                                                    </div>

                                                    <div>
                                                        <label class="field-label">{ "Descripción" }</label>
                                                        <textarea
                                                            class="textarea"
                                                            rows="3"
                                                            placeholder="Describe el origen, frecuencia o uso de esta tabla…"
                                                            value={(*edit_desc).clone()}
                                                            oninput={{
                                                                let s = edit_desc.clone();
                                                                Callback::from(move |e: InputEvent| {
                                                                    if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() {
                                                                        s.set(el.value());
                                                                    }
                                                                })
                                                            }}
                                                        />
                                                    </div>

                                                    { if let Some(c) = cat_entry {
                                                        if !c.created_at.is_empty() {
                                                            html! {
                                                                <div class="muted" style="font-size: 11.5px;">
                                                                    { format!("Registrada en catálogo: {}", c.created_at) }
                                                                </div>
                                                            }
                                                        } else { html! {} }
                                                    } else { html! {} } }

                                                    <div class="row" style="justify-content: flex-end;">
                                                        <button type="submit" class="btn btn-primary" disabled={*saving_meta}>
                                                            { icon_check(13) }
                                                            <span>{ if *saving_meta { "Guardando…" } else { "Guardar metadatos" } }</span>
                                                        </button>
                                                    </div>
                                                </div>
                                            </form>
                                        </div>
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
                                            { "Catálogo organizado en capas Medallion (Bronze, Silver y Gold). Crea tablas, edita metadatos o explora su estructura y vista previa." }
                                        </p>
                                    </div>
                                    <div class="row-wrap" style="gap: 6px;">
                                        <button
                                            class="btn"
                                            onclick={{
                                                let create_open = create_open.clone();
                                                let create_err = create_err.clone();
                                                Callback::from(move |_| {
                                                    create_err.set(None);
                                                    create_open.set(true);
                                                })
                                            }}
                                        >
                                            { icon_plus(13) }
                                            <span>{ "Nueva tabla" }</span>
                                        </button>
                                        <button class="btn btn-primary" onclick={props.on_navigate_upload.reform(|_| ())}>
                                            { icon_upload(13) }
                                            <span>{ "Cargar CSV" }</span>
                                        </button>
                                    </div>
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
                                        <span class="card-title">{ format!("Catálogo de tablas ({})", all_tables.len()) }</span>
                                    </div>
                                    { if all_tables.is_empty() {
                                        html! {
                                            <div class="empty-state">
                                                { icon_database(22) }
                                                <div class="empty-state-title">{ "Aún no hay tablas registradas" }</div>
                                                <div class="empty-state-desc">
                                                    { "Crea una tabla vacía o sube tu primer archivo CSV desde Add Data." }
                                                </div>
                                                <div class="row" style="gap: 8px;">
                                                    <button
                                                        class="btn btn-sm"
                                                        onclick={{
                                                            let create_open = create_open.clone();
                                                            Callback::from(move |_| create_open.set(true))
                                                        }}
                                                    >
                                                        { icon_plus(12) }
                                                        <span>{ "Nueva tabla" }</span>
                                                    </button>
                                                    <button class="btn btn-sm btn-primary" onclick={props.on_navigate_upload.reform(|_| ())}>
                                                        { icon_upload(12) }
                                                        <span>{ "Ir a Add Data" }</span>
                                                    </button>
                                                </div>
                                            </div>
                                        }
                                    } else {
                                        html! {
                                            <div style="overflow-x: auto;">
                                                <table class="simple-table">
                                                    <thead>
                                                        <tr>
                                                            <th>{ "Esquema" }</th>
                                                            <th>{ "Tabla" }</th>
                                                            <th style="text-align: right;">{ "Filas" }</th>
                                                            <th>{ "Owner" }</th>
                                                            <th>{ "Descripción" }</th>
                                                            <th style="text-align: right;">{ "Acciones" }</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        { for all_tables.into_iter().map(|(sc, tbl)| {
                                                            let cat = catalog_map.get(&tbl.to_lowercase());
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
                                                                    <td style="width: 96px;">
                                                                        <span class={format!("badge badge-{sc}")} style="text-transform: uppercase; font-size: 10px;">
                                                                            { &sc }
                                                                        </span>
                                                                    </td>
                                                                    <td class="mono" style="font-weight: 600;">{ &tbl }</td>
                                                                    <td class="mono tabular" style="text-align: right; color: var(--text-secondary);">
                                                                        { cat.map(|c| format_int_commas(c.row_count)).unwrap_or_else(|| "—".into()) }
                                                                    </td>
                                                                    <td>
                                                                        <span class="badge mono" style="font-size: 10.5px;">
                                                                            { cat.filter(|c| !c.owner.is_empty()).map(|c| c.owner.as_str()).unwrap_or("—") }
                                                                        </span>
                                                                    </td>
                                                                    <td class="muted truncate" style="max-width: 220px;">
                                                                        { cat.filter(|c| !c.description.is_empty()).map(|c| c.description.as_str()).unwrap_or("—") }
                                                                    </td>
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
                                            </div>
                                        }
                                    } }
                                </div>
                            </div>
                        </div>
                    }
                } }
            </section>

            { if *create_open {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let open = create_open.clone();
                            Callback::from(move |_| open.set(false))
                        }}
                    >
                        <form
                            class="modal-card"
                            style="width: 560px;"
                            onsubmit={on_create_submit}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_table(15) }
                                    <span>{ "Crear nueva tabla en SQLite" }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let open = create_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*create_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div class="row-wrap" style="gap: 10px;">
                                <div style="width: 150px;">
                                    <label class="field-label">{ "Esquema" }</label>
                                    <select
                                        class="select input-full"
                                        value={(*new_schema).clone()}
                                        onchange={{
                                            let s = new_schema.clone();
                                            Callback::from(move |e: Event| {
                                                if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                    s.set(el.value());
                                                }
                                            })
                                        }}
                                    >
                                        <option value="bronze">{ "bronze" }</option>
                                        <option value="silver">{ "silver" }</option>
                                        <option value="gold">{ "gold" }</option>
                                    </select>
                                </div>
                                <div style="flex: 1; min-width: 180px;">
                                    <label class="field-label">{ "Nombre de tabla" }</label>
                                    <input
                                        class="input input-full mono"
                                        type="text"
                                        required=true
                                        placeholder="ej. clientes_peru"
                                        value={(*new_table).clone()}
                                        oninput={{
                                            let s = new_table.clone();
                                            Callback::from(move |e: InputEvent| {
                                                if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                    s.set(el.value());
                                                }
                                            })
                                        }}
                                    />
                                </div>
                            </div>

                            <div>
                                <label class="field-label">{ "Descripción (opcional)" }</label>
                                <input
                                    class="input input-full"
                                    type="text"
                                    placeholder="Propósito de la tabla en el catálogo…"
                                    value={(*new_desc).clone()}
                                    oninput={{
                                        let s = new_desc.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                s.set(el.value());
                                            }
                                        })
                                    }}
                                />
                            </div>

                            <div class="stack" style="gap: 8px;">
                                <div class="row-between">
                                    <span class="field-label" style="margin: 0;">{ "Columnas" }</span>
                                    <button
                                        type="button"
                                        class="btn btn-sm"
                                        onclick={{
                                            let cols = new_cols.clone();
                                            Callback::from(move |_| {
                                                let mut next = (*cols).clone();
                                                let idx = next.len() + 1;
                                                next.push(ColumnInfo {
                                                    name: format!("columna_{idx}"),
                                                    col_type: "TEXT".to_string(),
                                                });
                                                cols.set(next);
                                            })
                                        }}
                                    >
                                        { icon_plus(11) }
                                        <span>{ "Agregar columna" }</span>
                                    </button>
                                </div>

                                <div class="stack" style="gap: 6px; max-height: 210px; overflow-y: auto;">
                                    { for new_cols.iter().enumerate().map(|(idx, col)| {
                                        let cols_name = new_cols.clone();
                                        let cols_type = new_cols.clone();
                                        let cols_del = new_cols.clone();
                                        html! {
                                            <div class="row" style="gap: 6px;">
                                                <input
                                                    class="input mono"
                                                    style="flex: 1;"
                                                    type="text"
                                                    required=true
                                                    value={col.name.clone()}
                                                    oninput={Callback::from(move |e: InputEvent| {
                                                        if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                            let mut next = (*cols_name).clone();
                                                            if let Some(c) = next.get_mut(idx) {
                                                                c.name = el.value();
                                                            }
                                                            cols_name.set(next);
                                                        }
                                                    })}
                                                />
                                                <select
                                                    class="select mono"
                                                    style="width: 120px;"
                                                    value={col.col_type.clone()}
                                                    onchange={Callback::from(move |e: Event| {
                                                        if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                            let mut next = (*cols_type).clone();
                                                            if let Some(c) = next.get_mut(idx) {
                                                                c.col_type = el.value();
                                                            }
                                                            cols_type.set(next);
                                                        }
                                                    })}
                                                >
                                                    <option value="TEXT">{ "TEXT" }</option>
                                                    <option value="INTEGER">{ "INTEGER" }</option>
                                                    <option value="REAL">{ "REAL" }</option>
                                                    <option value="NUMERIC">{ "NUMERIC" }</option>
                                                    <option value="BLOB">{ "BLOB" }</option>
                                                </select>
                                                <button
                                                    type="button"
                                                    class="icon-btn"
                                                    title="Quitar columna"
                                                    disabled={new_cols.len() <= 1}
                                                    onclick={Callback::from(move |_| {
                                                        let mut next = (*cols_del).clone();
                                                        if next.len() > 1 {
                                                            next.remove(idx);
                                                            cols_del.set(next);
                                                        }
                                                    })}
                                                >
                                                    { icon_close(13) }
                                                </button>
                                            </div>
                                        }
                                    }) }
                                </div>
                            </div>

                            <div class="row" style="justify-content: flex-end;">
                                <button
                                    type="button"
                                    class="btn"
                                    onclick={{
                                        let open = create_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*creating}>
                                    { if *creating { "Creando…" } else { "Crear tabla" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}
