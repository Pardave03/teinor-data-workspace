use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use crate::api;
use crate::models::ActivityRecord;

#[function_component(ActivityPage)]
pub fn activity_page() -> Html {
    let records = use_state(Vec::<ActivityRecord>::new);
    let loading = use_state(|| true);
    let error = use_state(|| None::<String>);
    let tick = use_state(|| 0u32);
    {
        let records = records.clone();
        let loading = loading.clone();
        let error = error.clone();
        let current = *tick;
        use_effect_with(current, move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                match api::get_activity().await {
                    Ok(items) => records.set(items),
                    Err(err) => error.set(Some(err)),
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
                    <h1 class="page-title">{"Activity"}</h1>
                    <p class="page-desc">{"Auditoría de cargas CSV, creación y ejecución de pipelines, consultas guardadas y cambios de configuración."}</p>
                </div>
                <button class="btn" onclick={{ let tick=tick.clone(); Callback::from(move |_| tick.set(*tick+1)) }}>{"↻ Actualizar"}</button>
            </div>
            { if let Some(err) = (*error).as_ref() { html!{<div class="alert-err">{err}</div>} } else { html!{} } }
            <div class="card">
                <div class="card-header">
                    <span>{format!("Actividad registrada ({})", records.len())}</span>
                    {if *loading {html!{<span class="pill pill-muted">{"Cargando..."}</span>} } else {html!{}}}
                </div>
                {if records.is_empty() {
                    html!{<div class="card-body" style="color:var(--text-muted);font-size:12.5px;">{"Todavía no hay actividades registradas. Las nuevas operaciones aparecerán aquí."}</div>}
                } else {
                    html!{<div class="table-wrap"><table class="data-table">
                        <thead><tr><th>{"Fecha"}</th><th>{"Usuario / Rol"}</th><th>{"Actividad"}</th><th>{"Recurso"}</th><th>{"Detalles"}</th></tr></thead>
                        <tbody>{for records.iter().map(|item| html!{<tr>
                            <td>{&item.created_at}</td><td><span class="pill pill-brand">{&item.actor}</span></td>
                            <td>{&item.action}</td><td class="mono">{&item.resource}</td><td>{&item.details}</td>
                        </tr>})}</tbody>
                    </table></div>}
                }}
            </div>
        </div>
    }
}
