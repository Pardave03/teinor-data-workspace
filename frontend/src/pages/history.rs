use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::api;
use crate::components::icons::{
    icon_alert, icon_close, icon_copy, icon_history, icon_play, icon_refresh, icon_search,
};
use crate::models::{copy_text_to_clipboard, format_int_commas, QueryHistoryItem};

#[derive(Properties, PartialEq)]
pub struct HistoryPageProps {
    pub on_open_sql: Callback<(String, String)>,
    pub on_notify: Callback<String>,
}

#[function_component(HistoryPage)]
pub fn history_page(props: &HistoryPageProps) -> Html {
    let items = use_state(Vec::<QueryHistoryItem>::new);
    let search = use_state(String::new);
    let status = use_state(|| "All".to_string());
    let limit = use_state(|| 50usize);
    let loading = use_state(|| true);
    let error = use_state(|| None::<String>);
    let reload_tick = use_state(|| 0u32);
    let selected = use_state(|| None::<QueryHistoryItem>);

    {
        let search_v = (*search).clone();
        let status_v = (*status).clone();
        let limit_v = *limit;
        let tick = *reload_tick;
        let items = items.clone();
        let loading = loading.clone();
        let error = error.clone();
        use_effect_with((search_v.clone(), status_v.clone(), limit_v, tick), move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                match api::get_query_history(&search_v, &status_v, limit_v).await {
                    Ok(res) => items.set(res.items),
                    Err(e) => error.set(Some(e)),
                }
                loading.set(false);
            });
            || ()
        });
    }

    let select_row = {
        let selected = selected.clone();
        Callback::from(move |item: QueryHistoryItem| {
            let id = item.id;
            selected.set(Some(item));
            let selected = selected.clone();
            spawn_local(async move {
                if let Ok(fresh) = api::get_query_history_by_id(id).await {
                    selected.set(Some(fresh));
                }
            });
        })
    };

    let total_count = items.len();
    let ok_count = items.iter().filter(|i| i.status == "Success").count();
    let err_count = total_count.saturating_sub(ok_count);
    let avg_ms = if total_count > 0 {
        items.iter().map(|i| i.duration_ms).sum::<f64>() / total_count as f64
    } else {
        0.0
    };
    let max_ms = items
        .iter()
        .map(|i| i.duration_ms)
        .fold(0.0_f64, f64::max)
        .max(1.0);

    html! {
        <div class="history-page">
            <div class="history-toolbar">
                <div class="row-wrap" style="gap: 10px; flex: 1; min-width: 240px;">
                    <div class="search-wrap" style="flex: 1; max-width: 340px;">
                        <span class="search-icon">{ icon_search(13) }</span>
                        <input
                            class="input input-sm"
                            type="text"
                            placeholder="Buscar en el texto SQL…"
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

                    <div class="segmented">
                        { for [("All", "Todos"), ("Success", "Success"), ("Failed", "Failed")].iter().map(|(val, lbl)| {
                            let active = status.as_str() == *val;
                            let status_s = status.clone();
                            let v = (*val).to_string();
                            html! {
                                <button
                                    class={if active { "seg-btn active" } else { "seg-btn" }}
                                    onclick={Callback::from(move |_| status_s.set(v.clone()))}
                                >
                                    { *lbl }
                                </button>
                            }
                        }) }
                    </div>
                </div>

                <div class="row" style="gap: 6px;">
                    <select
                        class="select select-sm mono"
                        value={limit.to_string()}
                        onchange={{
                            let limit = limit.clone();
                            Callback::from(move |e: Event| {
                                if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                    if let Ok(n) = el.value().parse::<usize>() {
                                        limit.set(n);
                                    }
                                }
                            })
                        }}
                    >
                        <option value="50">{ "Últimas 50" }</option>
                        <option value="100">{ "Últimas 100" }</option>
                        <option value="200">{ "Últimas 200" }</option>
                    </select>
                    <button
                        class="btn btn-sm"
                        disabled={*loading}
                        onclick={{
                            let reload_tick = reload_tick.clone();
                            Callback::from(move |_| reload_tick.set(*reload_tick + 1))
                        }}
                    >
                        { icon_refresh(12) }
                        <span>{ "Actualizar" }</span>
                    </button>
                </div>
            </div>

            <div class="history-stats-strip">
                <span>{ "Ejecuciones: " }<strong>{ total_count }</strong></span>
                <span>{ "Exitosas: " }<strong style="color: var(--ok-text);">{ ok_count }</strong></span>
                <span>{ "Fallidas: " }<strong style="color: var(--err-text);">{ err_count }</strong></span>
                <span>{ "Promedio: " }<strong>{ format!("{avg_ms:.2} ms") }</strong></span>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! {
                    <div style="padding: 12px 16px;">
                        <div class="alert alert-err">
                            { icon_alert(15) }
                            <span>{ err }</span>
                        </div>
                    </div>
                }
            } else { html! {} } }

            <div class="history-split">
                <div class="history-table-pane">
                    { if items.is_empty() {
                        html! {
                            <div class="empty-state">
                                { icon_history(22) }
                                <div class="empty-state-title">
                                    { if *loading { "Cargando historial…" } else { "Sin consultas coincidentes" } }
                                </div>
                                <div class="empty-state-desc">
                                    { "Ajusta los filtros o ejecuta una consulta desde Worksheets." }
                                </div>
                            </div>
                        }
                    } else {
                        html! {
                            <table class="sn-grid">
                                <thead>
                                    <tr>
                                        <th style="width: 64px;">{ "ID" }</th>
                                        <th style="width: 96px;">{ "Estado" }</th>
                                        <th>{ "Consulta SQL" }</th>
                                        <th class="num-col" style="width: 78px;">{ "Filas" }</th>
                                        <th style="width: 148px;">{ "Duración" }</th>
                                        <th style="width: 146px;">{ "Ejecutado" }</th>
                                        <th style="width: 72px; text-align: right;">{ "" }</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    { for items.iter().map(|item| {
                                        let ok = item.status == "Success";
                                        let is_sel = selected.as_ref().map(|s| s.id == item.id).unwrap_or(false);
                                        let pct = ((item.duration_ms / max_ms) * 100.0).clamp(3.0, 100.0);
                                        let row_cb = {
                                            let select_row = select_row.clone();
                                            let item_c = item.clone();
                                            Callback::from(move |_| select_row.emit(item_c.clone()))
                                        };
                                        let open_cb = {
                                            let on_open = props.on_open_sql.clone();
                                            let sql_c = item.query_text.clone();
                                            let title_c = format!("Query #{}", item.id);
                                            Callback::from(move |e: MouseEvent| {
                                                e.stop_propagation();
                                                on_open.emit((sql_c.clone(), title_c.clone()));
                                            })
                                        };

                                        html! {
                                            <tr
                                                class={if is_sel { "selected" } else { "" }}
                                                style="cursor: pointer;"
                                                onclick={row_cb}
                                            >
                                                <td class="mono muted tabular">{ format!("#{}", item.id) }</td>
                                                <td class="sans-cell">
                                                    <span class="row" style="gap: 6px;">
                                                        <span class={if ok { "status-dot ok" } else { "status-dot err" }} style="box-shadow: none;" />
                                                        <span style="font-size: 11.5px;">{ &item.status }</span>
                                                    </span>
                                                </td>
                                                <td class="mono truncate" style="max-width: 440px;" title={item.query_text.clone()}>
                                                    { &item.query_text }
                                                </td>
                                                <td class="num-col">{ format_int_commas(item.rows_returned) }</td>
                                                <td class="sans-cell">
                                                    <div class="duration-cell">
                                                        <div class="duration-bar-track">
                                                            <div
                                                                class={if ok { "duration-bar-fill" } else { "duration-bar-fill err" }}
                                                                style={format!("width: {pct:.1}%;")}
                                                            />
                                                        </div>
                                                        <span class="mono" style="font-size: 11px; color: var(--text-secondary);">
                                                            { format!("{:.2} ms", item.duration_ms) }
                                                        </span>
                                                    </div>
                                                </td>
                                                <td class="mono muted" style="font-size: 11px;">{ &item.executed_at }</td>
                                                <td class="sans-cell" style="text-align: right;">
                                                    <button class="btn btn-sm" style="height: 22px; padding: 0 7px; font-size: 11px;" onclick={open_cb}>
                                                        { "Abrir" }
                                                    </button>
                                                </td>
                                            </tr>
                                        }
                                    }) }
                                </tbody>
                            </table>
                        }
                    } }
                </div>

                { if let Some(sel) = (*selected).as_ref() {
                    let ok = sel.status == "Success";
                    let copy_sql = sel.query_text.clone();
                    let on_notify = props.on_notify.clone();
                    let open_sql = sel.query_text.clone();
                    let open_title = format!("Query #{}", sel.id);
                    html! {
                        <aside class="history-detail-pane">
                            <div class="panel-header">
                                <div class="row" style="gap: 8px;">
                                    <span class="panel-title mono">{ format!("Query #{}", sel.id) }</span>
                                    <span class={if ok { "badge badge-ok" } else { "badge badge-err" }}>
                                        { &sel.status }
                                    </span>
                                </div>
                                <button
                                    class="icon-btn icon-btn-sm"
                                    title="Cerrar detalle"
                                    onclick={{
                                        let selected = selected.clone();
                                        Callback::from(move |_| selected.set(None))
                                    }}
                                >
                                    { icon_close(13) }
                                </button>
                            </div>

                            <div class="stack" style="padding: 14px; gap: 14px;">
                                <div style="display: grid; grid-template-columns: repeat(2, 1fr); gap: 8px;">
                                    <div class="medallion-item" style="gap: 2px;">
                                        <span class="muted" style="font-size: 10px; font-weight: 700; text-transform: uppercase;">{ "Duración" }</span>
                                        <span class="mono tabular" style="font-size: 13px; font-weight: 700;">{ format!("{:.2} ms", sel.duration_ms) }</span>
                                    </div>
                                    <div class="medallion-item" style="gap: 2px;">
                                        <span class="muted" style="font-size: 10px; font-weight: 700; text-transform: uppercase;">{ "Filas" }</span>
                                        <span class="mono tabular" style="font-size: 13px; font-weight: 700;">{ format_int_commas(sel.rows_returned) }</span>
                                    </div>
                                </div>

                                <div>
                                    <span class="muted" style="font-size: 10.5px; font-weight: 700; text-transform: uppercase; display: block; margin-bottom: 3px;">
                                        { "Fecha de ejecución" }
                                    </span>
                                    <span class="mono" style="font-size: 12px; color: var(--text-secondary);">{ &sel.executed_at }</span>
                                </div>

                                <div>
                                    <div class="row-between" style="margin-bottom: 6px;">
                                        <span class="muted" style="font-size: 10.5px; font-weight: 700; text-transform: uppercase;">
                                            { "Texto SQL" }
                                        </span>
                                        <button
                                            class="btn btn-sm btn-ghost"
                                            style="height: 22px;"
                                            onclick={Callback::from(move |_| {
                                                copy_text_to_clipboard(&copy_sql);
                                                on_notify.emit("SQL copiado al portapapeles.".to_string());
                                            })}
                                        >
                                            { icon_copy(11) }
                                            <span>{ "Copiar" }</span>
                                        </button>
                                    </div>
                                    <pre class="code-block">{ &sel.query_text }</pre>
                                </div>

                                { if let Some(err_msg) = &sel.error_message {
                                    html! {
                                        <div class="alert alert-err" style="flex-direction: column; gap: 4px;">
                                            <div class="row" style="gap: 6px; font-weight: 600;">
                                                { icon_alert(14) }
                                                <span>{ "Detalle del error" }</span>
                                            </div>
                                            <div class="mono" style="font-size: 11px; word-break: break-word;">{ err_msg }</div>
                                        </div>
                                    }
                                } else { html! {} } }

                                <button
                                    class="btn btn-primary"
                                    style="width: 100%;"
                                    onclick={props.on_open_sql.reform(move |_| (open_sql.clone(), open_title.clone()))}
                                >
                                    { icon_play(11) }
                                    <span>{ "Abrir en Worksheet" }</span>
                                </button>
                            </div>
                        </aside>
                    }
                } else { html! {} } }
            </div>
        </div>
    }
}
