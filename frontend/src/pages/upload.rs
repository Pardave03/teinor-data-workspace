use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{DragEvent, File, HtmlInputElement};
use yew::prelude::*;

use crate::api;
use crate::components::icons::{
    icon_alert, icon_check, icon_dashboard, icon_file_csv, icon_history, icon_play, icon_refresh,
    icon_table, icon_upload,
};
use crate::models::{
    format_bytes, format_int_commas, is_valid_identifier, parse_csv_preview, sanitize_table_name,
    DatabaseTreeResponse, UploadCsvResponse, UploadHistoryItem,
};

#[derive(Properties, PartialEq)]
pub struct UploadPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub on_upload_success: Callback<(String, String)>,
    pub on_open_table: Callback<(String, String)>,
    pub on_open_sql: Callback<(String, String)>,
    pub on_open_dashboard: Callback<String>,
}

#[function_component(UploadPage)]
pub fn upload_page(props: &UploadPageProps) -> Html {
    let selected_file = use_state(|| None::<File>);
    let file_name = use_state(String::new);
    let file_size = use_state(|| 0.0_f64);
    let preview_cols = use_state(Vec::<String>::new);
    let preview_rows = use_state(Vec::<Vec<String>>::new);
    let drag_over = use_state(|| false);

    let schema = use_state(|| "bronze".to_string());
    let table_name = use_state(String::new);
    let mode = use_state(|| "replace".to_string());
    let uploading = use_state(|| false);
    let error = use_state(|| None::<String>);
    let result = use_state(|| None::<UploadCsvResponse>);

    // Real upload history (/api/upload/history)
    let history = use_state(Vec::<UploadHistoryItem>::new);
    let history_loading = use_state(|| false);
    let history_tick = use_state(|| 0u32);

    {
        let tick = *history_tick;
        let history = history.clone();
        let history_loading = history_loading.clone();
        use_effect_with(tick, move |_| {
            spawn_local(async move {
                history_loading.set(true);
                if let Ok(items) = api::get_upload_history(50).await {
                    history.set(items);
                }
                history_loading.set(false);
            });
            || ()
        });
    }

    let process_file = {
        let selected_file = selected_file.clone();
        let file_name = file_name.clone();
        let file_size = file_size.clone();
        let preview_cols = preview_cols.clone();
        let preview_rows = preview_rows.clone();
        let table_name = table_name.clone();
        let error = error.clone();
        let result = result.clone();
        Callback::from(move |file: File| {
            error.set(None);
            result.set(None);
            let name = file.name();
            if !name.to_lowercase().ends_with(".csv") {
                error.set(Some("Solo se admiten archivos con extensión .csv.".to_string()));
                return;
            }
            file_size.set(file.size());
            file_name.set(name.clone());
            table_name.set(sanitize_table_name(&name));
            selected_file.set(Some(file.clone()));
            let preview_cols = preview_cols.clone();
            let preview_rows = preview_rows.clone();
            spawn_local(async move {
                if let Ok(val) = JsFuture::from(file.text()).await {
                    if let Some(txt) = val.as_string() {
                        let (cols, rows) = parse_csv_preview(&txt, 10);
                        preview_cols.set(cols);
                        preview_rows.set(rows);
                    }
                }
            });
        })
    };

    let on_file_input = {
        let process_file = process_file.clone();
        Callback::from(move |e: Event| {
            if let Some(input) = e.target_dyn_into::<HtmlInputElement>() {
                if let Some(files) = input.files() {
                    if let Some(file) = files.get(0) {
                        process_file.emit(file);
                    }
                }
            }
        })
    };

    let on_drag_over = {
        let drag_over = drag_over.clone();
        Callback::from(move |e: DragEvent| {
            e.prevent_default();
            if !*drag_over {
                drag_over.set(true);
            }
        })
    };

    let on_drag_leave = {
        let drag_over = drag_over.clone();
        Callback::from(move |e: DragEvent| {
            e.prevent_default();
            drag_over.set(false);
        })
    };

    let on_drop = {
        let drag_over = drag_over.clone();
        let process_file = process_file.clone();
        Callback::from(move |e: DragEvent| {
            e.prevent_default();
            drag_over.set(false);
            if let Some(dt) = e.data_transfer() {
                if let Some(files) = dt.files() {
                    if let Some(file) = files.get(0) {
                        process_file.emit(file);
                    }
                }
            }
        })
    };

    let effective_table = table_name.trim().to_lowercase();
    let name_valid = effective_table.is_empty() || is_valid_identifier(&effective_table);
    let existing_schema = if !effective_table.is_empty() {
        props
            .db_tree
            .as_ref()
            .and_then(|t| t.find_schema_of(&effective_table))
    } else {
        None
    };
    let schema_conflict = existing_schema
        .map(|s| s != schema.as_str())
        .unwrap_or(false);
    let schema_match = existing_schema
        .map(|s| s == schema.as_str())
        .unwrap_or(false);

    let on_submit = {
        let selected_file = selected_file.clone();
        let schema = schema.clone();
        let table_name = table_name.clone();
        let mode = mode.clone();
        let uploading = uploading.clone();
        let error = error.clone();
        let result = result.clone();
        let history_tick = history_tick.clone();
        let on_upload_success = props.on_upload_success.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(file) = (*selected_file).clone() else {
                error.set(Some("Selecciona un archivo .csv primero.".to_string()));
                return;
            };
            if schema_conflict {
                error.set(Some(format!(
                    "La tabla '{}' ya existe en el esquema '{}'. Cambia de esquema o usa otro nombre.",
                    table_name.trim().to_lowercase(),
                    existing_schema.unwrap_or("")
                )));
                return;
            }
            if !table_name.trim().is_empty() && !is_valid_identifier(&table_name) {
                error.set(Some("El nombre de tabla debe empezar con letra o '_' y contener solo letras, números o '_'.".to_string()));
                return;
            }

            let sc = (*schema).clone();
            let tb = (*table_name).trim().to_lowercase();
            let md = (*mode).clone();
            let uploading = uploading.clone();
            let error = error.clone();
            let result = result.clone();
            let history_tick = history_tick.clone();
            let on_upload_success = on_upload_success.clone();
            spawn_local(async move {
                uploading.set(true);
                error.set(None);
                match api::upload_csv(&file, &sc, &tb, &md).await {
                    Ok(res) => {
                        let s = res.schema_name.clone();
                        let t = res.table_name.clone();
                        result.set(Some(res));
                        history_tick.set(*history_tick + 1);
                        on_upload_success.emit((s, t));
                    }
                    Err(err) => {
                        error.set(Some(err));
                        history_tick.set(*history_tick + 1);
                    }
                }
                uploading.set(false);
            });
        })
    };

    let existing_in_schema: Vec<String> = props
        .db_tree
        .as_ref()
        .map(|t| t.tables_for(&schema).to_vec())
        .unwrap_or_default();

    let dropzone_cls = if *drag_over {
        "dropzone drag-over"
    } else if selected_file.is_some() {
        "dropzone has-file"
    } else {
        "dropzone"
    };

    html! {
        <div class="page-scroll">
            <div class="page-container">
                <div class="page-header">
                    <div>
                        <h1 class="page-title">{ "Add Data · Carga de CSV" }</h1>
                        <p class="page-desc">
                            { "Importa archivos CSV hacia SQLite en las capas Bronze, Silver o Gold con historial persistente de cargas." }
                        </p>
                    </div>
                </div>

                <div class="upload-grid">
                    <form class="card" onsubmit={on_submit}>
                        <div class="card-header">
                            <span class="card-title">
                                { icon_upload(14) }
                                <span>{ "Cargar archivo CSV en tabla" }</span>
                            </span>
                            <span class="badge mono">{ "POST /api/upload/csv" }</span>
                        </div>

                        <div class="card-body stack" style="gap: 14px;">
                            <div
                                class={dropzone_cls}
                                ondragover={on_drag_over}
                                ondragleave={on_drag_leave}
                                ondrop={on_drop}
                            >
                                <input
                                    class="dropzone-input"
                                    type="file"
                                    accept=".csv,text/csv"
                                    onchange={on_file_input}
                                />
                                { if selected_file.is_some() {
                                    html! {
                                        <>
                                            <span style="color: var(--brand); display: flex;">{ icon_file_csv(24) }</span>
                                            <div style="font-weight: 600; font-size: 13px; color: var(--text);">{ &*file_name }</div>
                                            <div class="muted tabular" style="font-size: 11.5px;">
                                                { format!("{} · {} columnas detectadas · click para cambiar", format_bytes(*file_size), preview_cols.len()) }
                                            </div>
                                        </>
                                    }
                                } else {
                                    html! {
                                        <>
                                            <span style="color: var(--text-muted); display: flex;">{ icon_upload(24) }</span>
                                            <div style="font-weight: 600; font-size: 13px; color: var(--text);">
                                                { "Arrastra un archivo .csv aquí o haz clic para seleccionar" }
                                            </div>
                                            <div class="muted" style="font-size: 11.5px;">
                                                { "Se mostrará una vista previa local antes de guardar en SQLite." }
                                            </div>
                                        </>
                                    }
                                } }
                            </div>

                            <div>
                                <span class="field-label">{ "Esquema destino" }</span>
                                <div class="schema-picker">
                                    { for [
                                        ("bronze", "Bronze", "Datos crudos"),
                                        ("silver", "Silver", "Depurados"),
                                        ("gold", "Gold", "Analítica / BI"),
                                    ].iter().map(|(key, label, sub)| {
                                        let active = schema.as_str() == *key;
                                        let sc_set = schema.clone();
                                        let val = (*key).to_string();
                                        html! {
                                            <button
                                                type="button"
                                                class={if active { "schema-option active" } else { "schema-option" }}
                                                onclick={Callback::from(move |_| sc_set.set(val.clone()))}
                                            >
                                                <div class="row" style="gap: 6px;">
                                                    <span class={format!("layer-dot {key}")} />
                                                    <strong style="font-size: 12px;">{ *label }</strong>
                                                </div>
                                                <span class="muted" style="font-size: 10.5px;">{ *sub }</span>
                                            </button>
                                        }
                                    }) }
                                </div>
                            </div>

                            <div class="row-wrap" style="align-items: flex-start; gap: 12px;">
                                <div style="flex: 1; min-width: 200px;">
                                    <label class="field-label">{ "Nombre de tabla" }</label>
                                    <input
                                        class="input input-full mono"
                                        type="text"
                                        placeholder="ej. ventas_enero"
                                        value={(*table_name).clone()}
                                        oninput={{
                                            let table_name = table_name.clone();
                                            Callback::from(move |e: InputEvent| {
                                                if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                    table_name.set(el.value());
                                                }
                                            })
                                        }}
                                    />
                                    { if !name_valid {
                                        html! { <div class="field-hint err">{ "Usa solo letras, números y '_' (iniciando con letra o '_')." }</div> }
                                    } else if schema_conflict {
                                        html! {
                                            <div class="field-hint err">
                                                { format!("Ya existe en '{}'. Elige ese esquema o renombra la tabla.", existing_schema.unwrap_or("")) }
                                            </div>
                                        }
                                    } else if schema_match {
                                        html! {
                                            <div class="field-hint warn">
                                                { if *mode == "replace" {
                                                    "La tabla ya existe: se reemplazarán sus datos actuales."
                                                } else {
                                                    "La tabla ya existe: se añadirán las nuevas filas."
                                                } }
                                            </div>
                                        }
                                    } else {
                                        html! { <div class="field-hint">{ "Si se deja vacío se usará el nombre del archivo." }</div> }
                                    } }
                                </div>

                                <div>
                                    <span class="field-label">{ "Modo de escritura" }</span>
                                    <div class="segmented" style="height: 30px; padding: 3px;">
                                        <button
                                            type="button"
                                            class={if *mode == "replace" { "seg-btn active" } else { "seg-btn" }}
                                            style="height: 22px;"
                                            onclick={{
                                                let mode = mode.clone();
                                                Callback::from(move |_| mode.set("replace".to_string()))
                                            }}
                                        >
                                            { "Replace" }
                                        </button>
                                        <button
                                            type="button"
                                            class={if *mode == "append" { "seg-btn active" } else { "seg-btn" }}
                                            style="height: 22px;"
                                            onclick={{
                                                let mode = mode.clone();
                                                Callback::from(move |_| mode.set("append".to_string()))
                                            }}
                                        >
                                            { "Append" }
                                        </button>
                                    </div>
                                    <div class="field-hint">
                                        { if *mode == "replace" { "Sobrescribe la tabla" } else { "Añade al final" } }
                                    </div>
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

                            { if let Some(res) = (*result).as_ref() {
                                let sc = res.schema_name.clone();
                                let tb = res.table_name.clone();
                                let tb_sql = res.table_name.clone();
                                let tb_dash = res.table_name.clone();
                                html! {
                                    <div class="alert alert-ok" style="flex-direction: column; gap: 10px;">
                                        <div class="row" style="gap: 7px; font-weight: 600;">
                                            { icon_check(15) }
                                            <span>
                                                { format!(
                                                    "Cargadas {} filas en {}.{} (total: {})",
                                                    format_int_commas(res.rows_inserted as i64),
                                                    res.schema_name,
                                                    res.table_name,
                                                    format_int_commas(res.total_rows)
                                                ) }
                                            </span>
                                        </div>
                                        <div class="row-wrap" style="gap: 5px;">
                                            { for res.columns.iter().map(|c| {
                                                html! { <span class="badge mono" style="font-size: 10.5px;">{ c }</span> }
                                            }) }
                                        </div>
                                        <div class="row-wrap" style="gap: 6px;">
                                            <button
                                                type="button"
                                                class="btn btn-sm btn-primary"
                                                onclick={props.on_open_table.reform(move |_| (sc.clone(), tb.clone()))}
                                            >
                                                { icon_table(12) }
                                                <span>{ "Explorar tabla" }</span>
                                            </button>
                                            <button
                                                type="button"
                                                class="btn btn-sm"
                                                onclick={props.on_open_sql.reform(move |_| (format!("SELECT *\nFROM \"{tb_sql}\"\nLIMIT 100;"), format!("{tb_sql}.sql")))}
                                            >
                                                { icon_play(10) }
                                                <span>{ "Consultar SQL" }</span>
                                            </button>
                                            <button
                                                type="button"
                                                class="btn btn-sm"
                                                onclick={props.on_open_dashboard.reform(move |_| tb_dash.clone())}
                                            >
                                                { icon_dashboard(12) }
                                                <span>{ "Ver Dashboard" }</span>
                                            </button>
                                        </div>
                                    </div>
                                }
                            } else { html! {} } }

                            <div class="row" style="justify-content: flex-end;">
                                <button
                                    class="btn btn-primary"
                                    type="submit"
                                    disabled={*uploading || selected_file.is_none() || !name_valid || schema_conflict}
                                >
                                    { icon_upload(13) }
                                    <span>{ if *uploading { "Importando…" } else { "Cargar CSV en SQLite" } }</span>
                                </button>
                            </div>
                        </div>
                    </form>

                    <div class="stack">
                        <div class="card">
                            <div class="card-header">
                                <span class="card-title">
                                    <span class={format!("layer-dot {}", *schema)} />
                                    <span>{ format!("Tablas en {}", schema.to_uppercase()) }</span>
                                </span>
                                <span class="badge tabular">{ existing_in_schema.len() }</span>
                            </div>
                            <div class="card-body">
                                { if existing_in_schema.is_empty() {
                                    html! {
                                        <div class="muted" style="font-size: 12px;">
                                            { "No hay tablas en este esquema todavía." }
                                        </div>
                                    }
                                } else {
                                    html! {
                                        <div class="row-wrap" style="gap: 6px;">
                                            { for existing_in_schema.into_iter().map(|tbl| {
                                                let t_set = table_name.clone();
                                                let t_val = tbl.clone();
                                                html! {
                                                    <button
                                                        type="button"
                                                        class="table-chip"
                                                        title="Usar este nombre de tabla (replace / append)"
                                                        onclick={Callback::from(move |_| t_set.set(t_val.clone()))}
                                                    >
                                                        { icon_table(10) }
                                                        <span>{ tbl }</span>
                                                    </button>
                                                }
                                            }) }
                                        </div>
                                    }
                                } }
                            </div>
                        </div>

                        <div class="card">
                            <div class="card-header">
                                <span class="card-title">{ "Requisitos del archivo" }</span>
                            </div>
                            <div class="card-body stack" style="gap: 8px; font-size: 12px; color: var(--text-secondary);">
                                <div class="row" style="align-items: flex-start; gap: 7px;">
                                    <span style="color: var(--ok); margin-top: 1px;">{ icon_check(13) }</span>
                                    <span>{ "Extensión .csv con al menos una fila de datos." }</span>
                                </div>
                                <div class="row" style="align-items: flex-start; gap: 7px;">
                                    <span style="color: var(--ok); margin-top: 1px;">{ icon_check(13) }</span>
                                    <span>{ "Primera fila con encabezados únicos (sin columnas duplicadas)." }</span>
                                </div>
                                <div class="row" style="align-items: flex-start; gap: 7px;">
                                    <span style="color: var(--ok); margin-top: 1px;">{ icon_check(13) }</span>
                                    <span>{ "Nombres de tabla únicos entre los esquemas Bronze, Silver y Gold." }</span>
                                </div>
                                <div class="row" style="align-items: flex-start; gap: 7px;">
                                    <span style="color: var(--ok); margin-top: 1px;">{ icon_check(13) }</span>
                                    <span>{ "Para Dashboards automáticos: columnas como fecha, categoria, producto, cantidad y precio_unitario." }</span>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                { if !preview_cols.is_empty() {
                    html! {
                        <div class="card">
                            <div class="card-header">
                                <span class="card-title">
                                    { icon_table(14) }
                                    <span>{ "Vista previa local (primeras 10 filas)" }</span>
                                </span>
                                <span class="badge tabular">{ format!("{} columnas", preview_cols.len()) }</span>
                            </div>
                            <div style="overflow-x: auto;">
                                <table class="sn-grid">
                                    <thead>
                                        <tr>
                                            <th class="row-idx-col">{ "#" }</th>
                                            { for preview_cols.iter().map(|c| html! { <th>{ c }</th> }) }
                                        </tr>
                                    </thead>
                                    <tbody>
                                        { for preview_rows.iter().enumerate().map(|(i, row)| html! {
                                            <tr>
                                                <td class="row-idx-col">{ i + 1 }</td>
                                                { for preview_cols.iter().enumerate().map(|(ci, _)| {
                                                    let cell = row.get(ci).map(String::as_str).unwrap_or("");
                                                    html! { <td class="sans-cell" title={cell.to_string()}>{ cell }</td> }
                                                }) }
                                            </tr>
                                        }) }
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    }
                } else { html! {} } }

                <div class="card">
                    <div class="card-header">
                        <span class="card-title">
                            { icon_history(14) }
                            <span>{ format!("Historial de cargas ({})", history.len()) }</span>
                        </span>
                        <button
                            class="btn btn-sm btn-ghost"
                            disabled={*history_loading}
                            onclick={{
                                let history_tick = history_tick.clone();
                                Callback::from(move |_| history_tick.set(*history_tick + 1))
                            }}
                        >
                            { icon_refresh(12) }
                            <span>{ "Actualizar" }</span>
                        </button>
                    </div>
                    { if history.is_empty() {
                        html! {
                            <div class="card-body muted" style="font-size: 12px;">
                                { if *history_loading { "Cargando historial…" } else { "Aún no hay cargas CSV registradas." } }
                            </div>
                        }
                    } else {
                        html! {
                            <div style="overflow-x: auto;">
                                <table class="simple-table">
                                    <thead>
                                        <tr>
                                            <th>{ "Archivo" }</th>
                                            <th>{ "Destino" }</th>
                                            <th>{ "Modo" }</th>
                                            <th style="text-align: right;">{ "Filas" }</th>
                                            <th>{ "Estado" }</th>
                                            <th>{ "Fecha" }</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        { for history.iter().map(|h| {
                                            let ok = h.status == "Success";
                                            let dest = if h.table_name.is_empty() {
                                                h.schema_name.clone()
                                            } else {
                                                format!("{}.{}", h.schema_name, h.table_name)
                                            };
                                            html! {
                                                <tr>
                                                    <td class="mono">{ &h.file_name }</td>
                                                    <td class="mono">{ dest }</td>
                                                    <td><span class="badge mono" style="font-size: 10.5px;">{ &h.mode }</span></td>
                                                    <td class="mono tabular" style="text-align: right;">
                                                        { h.rows_inserted.map(format_int_commas).unwrap_or_else(|| "0".into()) }
                                                    </td>
                                                    <td title={h.error_message.clone().unwrap_or_default()}>
                                                        <span class={if ok { "badge badge-ok" } else { "badge badge-err" }}>
                                                            { &h.status }
                                                        </span>
                                                        { if let Some(msg) = h.error_message.as_ref() {
                                                            html! { <div class="muted" style="font-size: 11px; margin-top: 2px;">{ msg }</div> }
                                                        } else { html! {} } }
                                                    </td>
                                                    <td class="mono muted" style="font-size: 11px;">{ &h.created_at }</td>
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
}
