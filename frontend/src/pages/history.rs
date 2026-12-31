use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::api;
use crate::models::QueryHistoryItem;

#[derive(Properties, PartialEq)]
pub struct HistoryPageProps {
    pub on_reuse_sql: Callback<(String, String)>,
}

#[function_component(HistoryPage)]
pub fn history_page(props: &HistoryPageProps) -> Html {
    let items = use_state(Vec::<QueryHistoryItem>::new);
    let search = use_state(String::new);
    let status = use_state(|| "All".to_string());
    let loading = use_state(|| true);
    let error = use_state(|| None::<String>);
    let reload_tick = use_state(|| 0u32);
    let selected_detail = use_state(|| None::<QueryHistoryItem>);

    {
        let search_v = (*search).clone();
        let status_v = (*status).clone();
        let tick = *reload_tick;
        let items = items.clone();
        let loading = loading.clone();
        let error = error.clone();
        use_effect_with((search_v.clone(), status_v.clone(), tick), move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                match api::get_query_history(&search_v, &status_v, 50).await {
                    Ok(res) => items.set(res.items),
                    Err(e) => error.set(Some(e)),
                }
                loading.set(false);
            });
            || ()
        });
    }

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "Query History" }</h1>
                        <span class="pill pill-ok">{ "GET /api/query/history" }</span>
                    </div>
                    <p class="page-desc">{ "Registro de consultas SQL ejecutadas y detalles de su resultado en el backend FastAPI." }</p>
                </div>
                <button
                    class="btn"
                    onclick={{
                        let reload_tick = reload_tick.clone();
                        Callback::from(move |_| reload_tick.set(*reload_tick + 1))
                    }}
                >
                    { "↻ Actualizar" }
                </button>
            </div>

            <div class="row-gap">
                <div style="flex: 1; min-width: 220px;">
                    <input
                        class="input"
                        type="text"
                        placeholder="Buscar texto SQL..."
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
                <div style="width: 170px;">
                    <select
                        class="select"
                        value={(*status).clone()}
                        onchange={{
                            let status = status.clone();
                            Callback::from(move |e: Event| {
                                if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                    status.set(el.value());
                                }
                            })
                        }}
                    >
                        <option value="All">{ "Todos los estados" }</option>
                        <option value="Success">{ "Success" }</option>
                        <option value="Failed">{ "Failed" }</option>
                    </select>
                </div>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            <div class="card">
                <div class="card-header">
                    <span>{ format!("Ejecuciones ({})", items.len()) }</span>
                    { if *loading { html! { <span class="pill pill-muted">{ "Cargando..." }</span> } } else { html! {} } }
                </div>
                { if items.is_empty() {
                    html! { <div class="card-body" style="color: var(--text-muted); font-size: 12.5px;">{ "Sin registros que coincidan." }</div> }
                } else {
                    html! {
                        <div class="table-wrap">
                            <table class="data-table">
                                <thead>
                                    <tr>
                                        <th>{ "ID" }</th>
                                        <th>{ "Consulta SQL" }</th>
                                        <th>{ "Estado" }</th>
                                        <th>{ "Filas" }</th>
                                        <th>{ "Tiempo" }</th>
                                        <th>{ "Fecha" }</th>
                                        <th>{ "Acción" }</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    { for items.iter().map(|item| {
                                        let ok = item.status == "Success";
                                        let sql_c = item.query_text.clone();
                                        let title_c = format!("Query_{}.sql", item.id);
                                        let cb = props.on_reuse_sql.reform(move |_| (sql_c.clone(), title_c.clone()));
                                        let detail_id = item.id;
                                        let selected_detail = selected_detail.clone();
                                        let detail_cb = Callback::from(move |_| {
                                            let selected_detail = selected_detail.clone();
                                            spawn_local(async move {
                                                if let Ok(detail) = api::get_query_history_detail(detail_id).await {
                                                    selected_detail.set(Some(detail));
                                                }
                                            });
                                        });
                                        html! {
                                            <tr>
                                                <td class="mono">{ format!("#{}", item.id) }</td>
                                                <td class="mono" title={item.error_message.clone().unwrap_or_default()}>{ &item.query_text }</td>
                                                <td><span class={if ok { "pill pill-ok" } else { "pill pill-err" }}>{ &item.status }</span></td>
                                                <td>{ item.rows_returned }</td>
                                                <td>{ format!("{:.2} ms", item.duration_ms) }</td>
                                                <td>{ &item.executed_at }</td>
                                                <td><div class="row-gap"><button class="btn" style="padding: 3px 8px; font-size: 11.5px;" onclick={detail_cb}>{ "Detalles" }</button><button class="btn" style="padding: 3px 8px; font-size: 11.5px;" onclick={cb}>{ "Abrir SQL" }</button></div></td>
                                            </tr>
                                        }
                                    }) }
                                </tbody>
                            </table>
                        </div>
                    }
                } }
            </div>
            { if let Some(detail) = (*selected_detail).as_ref() {
                html! { <div class="card" style="margin-top: 14px;">
                    <div class="card-header"><span>{format!("Detalles de ejecución #{}", detail.id)}</span><button class="btn" onclick={{let selected_detail=selected_detail.clone(); Callback::from(move |_| selected_detail.set(None))}}>{"Cerrar"}</button></div>
                    <div class="card-body" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:12px;">
                        <div><div class="kpi-hint">{"Estado"}</div><strong>{&detail.status}</strong></div>
                        <div><div class="kpi-hint">{"Duración"}</div><strong>{format!("{:.2} ms", detail.duration_ms)}</strong></div>
                        <div><div class="kpi-hint">{"Filas devueltas"}</div><strong>{detail.rows_returned}</strong></div>
                        <div><div class="kpi-hint">{"Fecha"}</div><strong>{&detail.executed_at}</strong></div>
                        <div style="grid-column:1/-1;"><div class="kpi-hint">{"SQL ejecutado"}</div><pre class="mono" style="white-space:pre-wrap;">{&detail.query_text}</pre></div>
                        {if let Some(msg)=detail.error_message.as_ref(){html!{<div style="grid-column:1/-1;"><div class="kpi-hint">{"Error"}</div><div class="alert-err">{msg}</div></div>}}else{html!{}}}
                    </div>
                </div> }
            } else { html!{} } }
        </div>
    }
}
