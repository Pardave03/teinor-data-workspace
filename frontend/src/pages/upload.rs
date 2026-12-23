use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{File, HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::api;
use crate::models::{parse_csv_preview, ImportHistoryItem, UploadCsvResponse};

#[derive(Properties, PartialEq)]
pub struct UploadPageProps {
    pub active_role: String,
    pub on_upload_success: Callback<(String, String)>,
}

#[function_component(UploadPage)]
pub fn upload_page(props: &UploadPageProps) -> Html {
    let selected_file = use_state(|| None::<File>);
    let file_name = use_state(String::new);
    let preview_cols = use_state(Vec::<String>::new);
    let preview_rows = use_state(Vec::<Vec<String>>::new);
    let schema = use_state(|| "bronze".to_string());
    let table_name = use_state(String::new);
    let mode = use_state(|| "replace".to_string());
    let loading = use_state(|| false);
    let error = use_state(|| None::<String>);
    let result = use_state(|| None::<UploadCsvResponse>);
    let history = use_state(Vec::<ImportHistoryItem>::new);
    let reload_tick = use_state(|| 0u32);

    {
        let history = history.clone();
        let error = error.clone();
        let tick = *reload_tick;
        use_effect_with(tick, move |_| {
            spawn_local(async move {
                match api::get_import_history().await {
                    Ok(items) => history.set(items),
                    Err(err) => error.set(Some(err)),
                }
            });
            || ()
        });
    }

    let on_file_change = {
        let selected_file = selected_file.clone();
        let file_name = file_name.clone();
        let preview_cols = preview_cols.clone();
        let preview_rows = preview_rows.clone();
        let error = error.clone();
        let result = result.clone();
        Callback::from(move |e: Event| {
            error.set(None);
            result.set(None);
            if let Some(input) = e.target_dyn_into::<HtmlInputElement>() {
                if let Some(files) = input.files() {
                    if let Some(file) = files.get(0) {
                        file_name.set(file.name());
                        selected_file.set(Some(file.clone()));
                        let preview_cols = preview_cols.clone();
                        let preview_rows = preview_rows.clone();
                        spawn_local(async move {
                            if let Ok(val) = JsFuture::from(file.text()).await {
                                if let Some(txt) = val.as_string() {
                                    let (cols, rows) = parse_csv_preview(&txt, 5);
                                    preview_cols.set(cols);
                                    preview_rows.set(rows);
                                }
                            }
                        });
                        return;
                    }
                }
            }
            selected_file.set(None);
            file_name.set(String::new());
            preview_cols.set(Vec::new());
            preview_rows.set(Vec::new());
        })
    };

    let on_submit = {
        let selected_file = selected_file.clone();
        let schema = schema.clone();
        let table_name = table_name.clone();
        let mode = mode.clone();
        let role = props.active_role.clone();
        let loading = loading.clone();
        let error = error.clone();
        let result = result.clone();
        let reload_tick = reload_tick.clone();
        let on_success = props.on_upload_success.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(file) = (*selected_file).clone() else {
                error.set(Some("Selecciona un archivo .csv primero.".to_string()));
                return;
            };
            let schema_val = (*schema).clone();
            let table_val = (*table_name).clone();
            let mode_val = (*mode).clone();
            let role_val = role.clone();
            let loading = loading.clone();
            let error = error.clone();
            let result = result.clone();
            let reload_tick = reload_tick.clone();
            let on_success = on_success.clone();
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                match api::upload_csv(&file, &schema_val, &table_val, &mode_val, &role_val).await {
                    Ok(res) => {
                        let s = res.schema_name.clone();
                        let t = res.table_name.clone();
                        result.set(Some(res));
                        reload_tick.set(*reload_tick + 1);
                        on_success.emit((s, t));
                    }
                    Err(err) => error.set(Some(err)),
                }
                loading.set(false);
            });
        })
    };

    html! {
        <div class="page-container">
            { if let Some(err) = (*error).as_ref() { html! { <div class="alert-err">{ err }</div> } } else { html! {} } }
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "Ingestion · Add data (CSV)" }</h1>
                        <span class="pill pill-brand">{ format!("Rol: {}", props.active_role) }</span>
                        <span class="pill pill-ok">{ "Historial persistente" }</span>
                    </div>
                    <p class="page-desc">{ "Carga CSV en las capas lógicas Bronze, Silver o Gold. Cada operación actualiza SQLite y queda registrada en el historial de cargas." }</p>
                </div>
            </div>

            <form class="card" onsubmit={on_submit}>
                <div class="card-header"><span>{ "Load CSV into Table" }</span></div>
                <div class="card-body" style="display: flex; flex-direction: column; gap: 14px;">
                    <div>
                        <label style="display: block; font-size: 12px; font-weight: 600; margin-bottom: 6px;">{ "Archivo CSV" }</label>
                        <input class="input" type="file" accept=".csv,text/csv" onchange={on_file_change} />
                        { if !file_name.is_empty() {
                            html! { <div class="kpi-hint" style="margin-top: 4px;">{ format!("Seleccionado: {}", *file_name) }</div> }
                        } else { html! {} } }
                    </div>

                    <div class="grid-3">
                        <div>
                            <label style="display: block; font-size: 12px; font-weight: 600; margin-bottom: 6px;">{ "Esquema destino" }</label>
                            <select
                                class="select"
                                value={(*schema).clone()}
                                onchange={{
                                    let schema = schema.clone();
                                    Callback::from(move |e: Event| {
                                        if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                            schema.set(el.value());
                                        }
                                    })
                                }}
                            >
                                <option value="bronze">{ "bronze (datos crudos)" }</option>
                                <option value="silver">{ "silver (depurados)" }</option>
                                <option value="gold">{ "gold (analítica / BI)" }</option>
                            </select>
                        </div>

                        <div>
                            <label style="display: block; font-size: 12px; font-weight: 600; margin-bottom: 6px;">{ "Nombre de tabla (opcional)" }</label>
                            <input
                                class="input"
                                type="text"
                                placeholder="Ej. inventario_sap"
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
                        </div>

                        <div>
                            <label style="display: block; font-size: 12px; font-weight: 600; margin-bottom: 6px;">{ "Modo de escritura" }</label>
                            <select
                                class="select"
                                value={(*mode).clone()}
                                onchange={{
                                    let mode = mode.clone();
                                    Callback::from(move |e: Event| {
                                        if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                            mode.set(el.value());
                                        }
                                    })
                                }}
                            >
                                <option value="replace">{ "replace (reemplazar tabla)" }</option>
                                <option value="append">{ "append (añadir filas)" }</option>
                            </select>
                        </div>
                    </div>

                    { if let Some(err) = (*error).as_ref() {
                        html! { <div class="alert-err">{ err }</div> }
                    } else { html! {} } }

                    { if let Some(res) = (*result).as_ref() {
                        html! {
                            <div class="alert-ok">
                                { format!("Tabla {}.{} cargada ({} filas insertadas, total {}). Snapshot guardado.", res.schema_name, res.table_name, res.rows_inserted, res.total_rows) }
                            </div>
                        }
                    } else { html! {} } }

                    <div class="row-gap">
                        <button class="btn btn-primary" type="submit" disabled={*loading}>
                            { if *loading { "Cargando en Rust..." } else { "↑ Cargar CSV en SQLite" } }
                        </button>
                    </div>
                </div>
            </form>

            { if !preview_cols.is_empty() {
                html! {
                    <div class="card">
                        <div class="card-header">
                            <span>{ "Vista previa local (primeras 5 filas)" }</span>
                            <span class="pill pill-muted">{ format!("{} columnas", preview_cols.len()) }</span>
                        </div>
                        <div class="table-wrap">
                            <table class="data-table">
                                <thead><tr>{ for preview_cols.iter().map(|c| html! { <th>{ c }</th> }) }</tr></thead>
                                <tbody>
                                    { for preview_rows.iter().map(|row| html! {
                                        <tr>{ for row.iter().map(|cell| html! { <td>{ cell }</td> }) }</tr>
                                    }) }
                                </tbody>
                            </table>
                        </div>
                    </div>
                }
            } else { html! {} } }

            <div class="card">
                <div class="card-header">
                    <span>{ format!("Copy / Import History ({})", history.len()) }</span>
                    <span class="pill pill-ok">{ "SQLite persistente" }</span>
                </div>
                { if history.is_empty() {
                    html! { <div class="card-body kpi-hint">{ "Aún no hay cargas CSV registradas en el historial." }</div> }
                } else {
                    html! {
                        <div class="table-wrap">
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        <th>{ "Archivo" }</th>
                                        <th>{ "Destino" }</th>
                                        <th>{ "Modo" }</th>
                                        <th>{ "Filas" }</th>
                                        <th>{ "Estado / detalle" }</th>
                                        <th>{ "Fecha" }</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    { for history.iter().map(|h| html! {
                                        <tr>
                                            <td class="mono">{ &h.file_name }</td>
                                            <td class="mono">{ format!("{}.{}", h.schema_name, h.table_name) }</td>
                                            <td><span class="pill pill-muted">{ &h.mode }</span></td>
                                            <td>{ h.rows_inserted }</td>
                                            <td title={h.error_message.clone().unwrap_or_default()}>
                                                <span class={if h.status == "Success" { "pill pill-ok" } else { "pill pill-err" }}>{ &h.status }</span>
                                                { if let Some(detail) = h.error_message.as_ref() { html! { <div class="kpi-hint">{ detail }</div> } } else { html! {} } }
                                            </td>
                                            <td>{ &h.created_at }</td>
                                        </tr>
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
