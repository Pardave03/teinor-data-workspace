use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::api;
use crate::models::{
    json_cell_to_string, ColumnInfo, DatabaseTreeResponse, TableDetailResponse, TableSnapshotItem,
};

#[derive(Properties, PartialEq)]
pub struct DatabasesPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub filter_schema: Option<String>,
    pub active_role: String,
    pub on_refresh: Callback<()>,
    pub on_open_table: Callback<(String, String)>,
    pub on_open_sql: Callback<(String, String)>,
    pub on_notify: Callback<String>,
}

#[function_component(DatabasesPage)]
pub fn databases_page(props: &DatabasesPageProps) -> Html {
    let modal_open = use_state(|| false);
    let new_schema = use_state(|| props.filter_schema.clone().unwrap_or_else(|| "bronze".to_string()));
    let new_table = use_state(String::new);
    let new_desc = use_state(String::new);
    let new_cols = use_state(|| {
        vec![
            ColumnInfo { name: "id".to_string(), col_type: "INTEGER".to_string() },
            ColumnInfo { name: "nombre".to_string(), col_type: "TEXT".to_string() },
            ColumnInfo { name: "monto".to_string(), col_type: "REAL".to_string() },
        ]
    });
    let create_err = use_state(|| None::<String>);
    let creating = use_state(|| false);

    let on_create_submit = {
        let new_schema = new_schema.clone();
        let new_table = new_table.clone();
        let new_desc = new_desc.clone();
        let new_cols = new_cols.clone();
        let role = props.active_role.clone();
        let modal_open = modal_open.clone();
        let create_err = create_err.clone();
        let creating = creating.clone();
        let on_refresh = props.on_refresh.clone();
        let on_open_table = props.on_open_table.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let sc = (*new_schema).clone();
            let tb = (*new_table).clone();
            let ds = (*new_desc).clone();
            let cols: Vec<ColumnInfo> = (*new_cols)
                .iter()
                .filter(|c| !c.name.trim().is_empty())
                .cloned()
                .collect();
            let role = role.clone();
            let modal_open = modal_open.clone();
            let create_err = create_err.clone();
            let creating = creating.clone();
            let on_refresh = on_refresh.clone();
            let on_open_table = on_open_table.clone();
            let on_notify = on_notify.clone();
            let tb_clear = new_table.clone();
            spawn_local(async move {
                creating.set(true);
                create_err.set(None);
                match api::create_table(&sc, &tb, &ds, cols, &role).await {
                    Ok(res) => {
                        tb_clear.set(String::new());
                        modal_open.set(false);
                        on_refresh.emit(());
                        on_notify.emit(format!("Tabla {}.{} creada.", res.schema_name, res.table_name));
                        on_open_table.emit((res.schema_name, res.table_name));
                    }
                    Err(err) => create_err.set(Some(err)),
                }
                creating.set(false);
            });
        })
    };

    let schemas_to_show: Vec<&str> = match props.filter_schema.as_deref() {
        Some("bronze") => vec!["bronze"],
        Some("silver") => vec!["silver"],
        Some("gold") => vec!["gold"],
        _ => vec!["bronze", "silver", "gold"],
    };

    let heading = match props.filter_schema.as_deref() {
        Some(s) => format!("Esquema {}", s.to_uppercase()),
        None => "Databases & Medallion Schemas".to_string(),
    };

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ heading }</h1>
                        <span class="pill pill-ok">{ "SQLite · Time Travel" }</span>
                    </div>
                    <p class="page-desc">{ "Crea tablas nuevas, sube CSV en Ingestion o explora tus capas Bronze, Silver y Gold." }</p>
                </div>
                <div class="row-gap">
                    <button class="btn" onclick={props.on_refresh.reform(|_| ())}>{ "↻ Actualizar" }</button>
                    <button class="btn btn-primary" onclick={{
                        let modal_open = modal_open.clone();
                        let create_err = create_err.clone();
                        Callback::from(move |_| { create_err.set(None); modal_open.set(true); })
                    }}>{ "+ Nueva tabla" }</button>
                </div>
            </div>

            <div class="grid-3">
                { for schemas_to_show.into_iter().map(|schema| {
                    let tables = props
                        .db_tree
                        .as_ref()
                        .map(|t| t.tables_for(schema).to_vec())
                        .unwrap_or_default();
                    let pill_cls = match schema {
                        "bronze" => "pill pill-warn",
                        "gold" => "pill pill-ok",
                        _ => "pill pill-muted",
                    };
                    html! {
                        <div class="card">
                            <div class="card-header">
                                <span class={pill_cls}>{ schema.to_uppercase() }</span>
                                <span class="pill pill-muted">{ format!("{} tablas", tables.len()) }</span>
                            </div>
                            <div class="card-body" style="display: flex; flex-direction: column; gap: 8px;">
                                { if tables.is_empty() {
                                    html! { <div class="kpi-hint">{ "Sin tablas en este esquema." }</div> }
                                } else {
                                    html! {
                                        <>
                                            { for tables.into_iter().map(|tbl| {
                                                let s1 = schema.to_string();
                                                let t1 = tbl.clone();
                                                let open_cb = props.on_open_table.reform(move |_| (s1.clone(), t1.clone()));
                                                let t2 = tbl.clone();
                                                let sql_cb = props.on_open_sql.reform(move |_| {
                                                    (format!("SELECT * FROM {t2} LIMIT 50;"), format!("{t2}.sql"))
                                                });
                                                html! {
                                                    <div class="row-between" style="padding: 8px 10px; border: 1px solid var(--border); border-radius: 8px;">
                                                        <span class="mono" style="font-weight: 600; font-size: 12.5px;">{ &tbl }</span>
                                                        <div class="row-gap" style="gap: 4px;">
                                                            <button class="btn" style="padding: 4px 8px; font-size: 11.5px;" onclick={open_cb}>{ "Explorar" }</button>
                                                            <button class="btn btn-soft" style="padding: 4px 8px; font-size: 11.5px;" onclick={sql_cb}>{ "SQL" }</button>
                                                        </div>
                                                    </div>
                                                }
                                            }) }
                                        </>
                                    }
                                } }
                            </div>
                        </div>
                    }
                }) }
            </div>

            { if *modal_open {
                html! {
                    <div class="modal-backdrop" onclick={{
                        let modal_open = modal_open.clone();
                        Callback::from(move |_| modal_open.set(false))
                    }}>
                        <form class="modal-card" style="width: 560px;" onsubmit={on_create_submit} onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}>
                            <div class="row-between">
                                <strong style="font-size: 15px;">{ "Crear nueva tabla en SQLite" }</strong>
                                <button type="button" class="icon-btn" onclick={{
                                    let modal_open = modal_open.clone();
                                    Callback::from(move |_| modal_open.set(false))
                                }}>{ "×" }</button>
                            </div>

                            { if let Some(err) = (*create_err).as_ref() {
                                html! { <div class="alert-err">{ err }</div> }
                            } else { html! {} } }

                            <div class="grid-2" style="gap: 10px;">
                                <select class="select" value={(*new_schema).clone()} onchange={{
                                    let s = new_schema.clone();
                                    Callback::from(move |e: Event| { if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() { s.set(el.value()); } })
                                }}>
                                    <option value="bronze">{ "Esquema: bronze" }</option>
                                    <option value="silver">{ "Esquema: silver" }</option>
                                    <option value="gold">{ "Esquema: gold" }</option>
                                </select>
                                <input class="input mono" type="text" required=true placeholder="Nombre de tabla (ej. clientes)" value={(*new_table).clone()} oninput={{
                                    let s = new_table.clone();
                                    Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                                }} />
                            </div>

                            <input class="input" type="text" placeholder="Descripción (opcional)" value={(*new_desc).clone()} oninput={{
                                let s = new_desc.clone();
                                Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                            }} />

                            <div style="display: flex; flex-direction: column; gap: 8px; max-height: 220px; overflow-y: auto;">
                                <div class="row-between">
                                    <span style="font-size: 12px; font-weight: 600;">{ "Columnas" }</span>
                                    <button type="button" class="btn btn-soft" style="padding: 3px 9px; font-size: 11.5px;" onclick={{
                                        let new_cols = new_cols.clone();
                                        Callback::from(move |_| {
                                            let mut next = (*new_cols).clone();
                                            let idx = next.len() + 1;
                                            next.push(ColumnInfo { name: format!("columna_{idx}"), col_type: "TEXT".to_string() });
                                            new_cols.set(next);
                                        })
                                    }}>{ "+ Agregar columna" }</button>
                                </div>
                                { for new_cols.iter().enumerate().map(|(idx, col)| {
                                    let cols_name = new_cols.clone();
                                    let cols_type = new_cols.clone();
                                    let cols_del = new_cols.clone();
                                    html! {
                                        <div class="row-gap">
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
                                                class="select"
                                                style="width: 130px;"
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
                                            </select>
                                            <button
                                                type="button"
                                                class="btn btn-danger"
                                                style="padding: 6px 9px;"
                                                onclick={Callback::from(move |_| {
                                                    let mut next = (*cols_del).clone();
                                                    if next.len() > 1 {
                                                        next.remove(idx);
                                                        cols_del.set(next);
                                                    }
                                                })}
                                            >{ "×" }</button>
                                        </div>
                                    }
                                }) }
                            </div>

                            <div class="row-gap" style="justify-content: flex-end;">
                                <button type="button" class="btn" onclick={{
                                    let modal_open = modal_open.clone();
                                    Callback::from(move |_| modal_open.set(false))
                                }}>{ "Cancelar" }</button>
                                <button type="submit" class="btn btn-primary" disabled={*creating}>
                                    { if *creating { "Creando..." } else { "Crear tabla" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct TableExplorerProps {
    pub schema: String,
    pub table: String,
    pub active_role: String,
    pub on_open_sql: Callback<(String, String)>,
    pub on_refresh_db: Callback<()>,
    pub on_notify: Callback<String>,
}

#[function_component(TableExplorerPage)]
pub fn table_explorer_page(props: &TableExplorerProps) -> Html {
    let detail = use_state(|| None::<TableDetailResponse>);
    let snapshots = use_state(Vec::<TableSnapshotItem>::new);
    let loading = use_state(|| true);
    let error = use_state(|| None::<String>);
    let reload_tick = use_state(|| 0u32);

    let clone_schema = use_state(|| "silver".to_string());
    let clone_name = use_state(|| format!("{}_clone", props.table));

    {
        let schema = props.schema.clone();
        let table = props.table.clone();
        let tick = *reload_tick;
        let detail = detail.clone();
        let snapshots = snapshots.clone();
        let loading = loading.clone();
        let error = error.clone();
        use_effect_with((schema.clone(), table.clone(), tick), move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                match api::get_table_details(&schema, &table).await {
                    Ok(d) => detail.set(Some(d)),
                    Err(e) => error.set(Some(e)),
                }
                if let Ok(snaps) = api::get_table_snapshots(&table).await {
                    snapshots.set(snaps);
                }
                loading.set(false);
            });
            || ()
        });
    }

    let sql_btn_cb = {
        let tbl = props.table.clone();
        props.on_open_sql.reform(move |_| {
            (
                format!("SELECT *\nFROM {tbl}\nLIMIT 50;"),
                format!("{tbl}_preview.sql"),
            )
        })
    };

    let on_clone = {
        let src_schema = props.schema.clone();
        let src_table = props.table.clone();
        let role = props.active_role.clone();
        let clone_schema = clone_schema.clone();
        let clone_name = clone_name.clone();
        let error = error.clone();
        let on_refresh_db = props.on_refresh_db.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let src_schema = src_schema.clone();
            let src_table = src_table.clone();
            let role = role.clone();
            let tgt_schema = (*clone_schema).clone();
            let tgt_name = (*clone_name).clone();
            let error = error.clone();
            let on_refresh_db = on_refresh_db.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                error.set(None);
                match api::clone_table(&src_schema, &src_table, &tgt_schema, &tgt_name, &role).await {
                    Ok(res) => {
                        on_refresh_db.emit(());
                        on_notify.emit(format!("Clonado en {} ({} filas)", res.target, res.row_count));
                    }
                    Err(err) => error.set(Some(err)),
                }
            });
        })
    };

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title mono">{ format!("{}.{}", props.schema, props.table) }</h1>
                        { if let Some(d) = (*detail).as_ref() {
                            html! { <span class="pill pill-brand">{ format!("{} filas · {} columnas", d.row_count, d.columns.len()) }</span> }
                        } else { html! {} } }
                    </div>
                    <p class="page-desc">{ "Inspección de esquema, muestra de datos, Time Travel (snapshots) y clonado rápido." }</p>
                </div>
                <button class="btn btn-primary" onclick={sql_btn_cb}>{ "{ } Consultar en SQL" }</button>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            { if *loading {
                html! { <div class="card"><div class="card-body">{ "Cargando tabla..." }</div></div> }
            } else if let Some(d) = (*detail).as_ref() {
                html! {
                    <>
                        <div class="grid-2">
                            <div class="card">
                                <div class="card-header"><span>{ "Columnas" }</span></div>
                                <div class="table-wrap">
                                    <table class="data-table">
                                        <thead><tr><th>{ "Columna" }</th><th>{ "Tipo SQLite" }</th></tr></thead>
                                        <tbody>
                                            { for d.columns.iter().map(|c| html! {
                                                <tr>
                                                    <td class="mono">{ &c.name }</td>
                                                    <td><span class="pill pill-muted">{ &c.col_type }</span></td>
                                                </tr>
                                            }) }
                                        </tbody>
                                    </table>
                                </div>
                            </div>

                            <div class="card">
                                <div class="card-header">
                                    <span>{ "Quick Clone (estilo Zero-Copy Clone)" }</span>
                                    <span class="pill pill-brand">{ format!("Rol: {}", props.active_role) }</span>
                                </div>
                                <form class="card-body" style="display: flex; flex-direction: column; gap: 10px;" onsubmit={on_clone}>
                                    <div class="kpi-hint">{ "Crea una copia aislada de esta tabla en otro esquema para pruebas o desarrollo." }</div>
                                    <select
                                        class="select"
                                        value={(*clone_schema).clone()}
                                        onchange={{
                                            let clone_schema = clone_schema.clone();
                                            Callback::from(move |e: Event| {
                                                if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                    clone_schema.set(el.value());
                                                }
                                            })
                                        }}
                                    >
                                        <option value="bronze">{ "bronze" }</option>
                                        <option value="silver">{ "silver" }</option>
                                        <option value="gold">{ "gold" }</option>
                                    </select>
                                    <input
                                        class="input mono"
                                        type="text"
                                        value={(*clone_name).clone()}
                                        oninput={{
                                            let clone_name = clone_name.clone();
                                            Callback::from(move |e: InputEvent| {
                                                if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                    clone_name.set(el.value());
                                                }
                                            })
                                        }}
                                    />
                                    <button class="btn btn-primary" type="submit">{ "Clonar tabla" }</button>
                                </form>
                            </div>
                        </div>

                        <div class="card">
                            <div class="card-header">
                                <span>{ format!("Time Travel · Snapshots ({})", snapshots.len()) }</span>
                                <span class="pill pill-ok">{ "Restauración por versión" }</span>
                            </div>
                            { if snapshots.is_empty() {
                                html! { <div class="card-body kpi-hint">{ "Sin versiones capturadas aún." }</div> }
                            } else {
                                html! {
                                    <div class="table-wrap">
                                        <table class="data-table">
                                            <thead>
                                                <tr>
                                                    <th>{ "Versión" }</th>
                                                    <th>{ "Filas" }</th>
                                                    <th>{ "Evento" }</th>
                                                    <th>{ "Fecha" }</th>
                                                    <th>{ "Acción" }</th>
                                                </tr>
                                            </thead>
                                            <tbody>
                                                { for snapshots.iter().map(|s| {
                                                    let snap_id = s.id;
                                                    let ver = s.version;
                                                    let tbl_c = props.table.clone();
                                                    let role_c = props.active_role.clone();
                                                    let error_c = error.clone();
                                                    let tick_c = reload_tick.clone();
                                                    let notify_c = props.on_notify.clone();
                                                    let refresh_c = props.on_refresh_db.clone();
                                                    let restore_cb = Callback::from(move |_| {
                                                        let tbl_c = tbl_c.clone();
                                                        let role_c = role_c.clone();
                                                        let error_c = error_c.clone();
                                                        let tick_c = tick_c.clone();
                                                        let notify_c = notify_c.clone();
                                                        let refresh_c = refresh_c.clone();
                                                        spawn_local(async move {
                                                            error_c.set(None);
                                                            match api::restore_table_snapshot(&tbl_c, snap_id, &role_c).await {
                                                                Ok(res) => {
                                                                    refresh_c.emit(());
                                                                    tick_c.set(*tick_c + 1);
                                                                    notify_c.emit(format!("Tabla restaurada desde v{ver} ({} filas)", res.row_count));
                                                                }
                                                                Err(e) => error_c.set(Some(e)),
                                                            }
                                                        });
                                                    });
                                                    html! {
                                                        <tr>
                                                            <td class="mono"><span class="pill pill-brand">{ format!("v{}", s.version) }</span></td>
                                                            <td>{ s.row_count }</td>
                                                            <td>{ &s.note }</td>
                                                            <td>{ &s.created_at }</td>
                                                            <td><button class="btn" style="padding: 3px 8px; font-size: 11.5px;" onclick={restore_cb}>{ "Restaurar" }</button></td>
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
                            <div class="card-header"><span>{ format!("Muestra de filas ({})", d.preview.len()) }</span></div>
                            <div class="table-wrap">
                                <table class="data-table">
                                    <thead><tr>{ for d.columns.iter().map(|c| html! { <th>{ &c.name }</th> }) }</tr></thead>
                                    <tbody>
                                        { for d.preview.iter().map(|row| html! {
                                            <tr>{ for row.iter().map(|v| html! { <td class="mono">{ json_cell_to_string(v) }</td> }) }</tr>
                                        }) }
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    </>
                }
            } else { html! {} } }
        </div>
    }
}
