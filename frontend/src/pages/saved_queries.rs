use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::api;
use crate::components::icons::{icon_refresh, icon_trash};
use crate::models::SavedQueryRecord;

#[derive(Properties, PartialEq)]
pub struct SavedQueriesPageProps {
    pub on_open_sql: Callback<(String, String)>,
    pub on_notify: Callback<String>,
}

#[function_component(SavedQueriesPage)]
pub fn saved_queries_page(props: &SavedQueriesPageProps) -> Html {
    let items = use_state(Vec::<SavedQueryRecord>::new);
    let loading = use_state(|| true);
    let error = use_state(|| None::<String>);
    let tick = use_state(|| 0u32);

    {
        let items = items.clone();
        let loading = loading.clone();
        let error = error.clone();
        let dep = *tick;
        use_effect_with(dep, move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                match api::get_saved_queries().await {
                    Ok(list) => items.set(list),
                    Err(e) => error.set(Some(e)),
                }
                loading.set(false);
            });
            || ()
        });
    }

    html! {
        <div class="pad" style="max-width: none;">
            <div class="row-between" style="margin-bottom: 12px;">
                <div>
                    <h2>{ "Consultas guardadas" }</h2>
                    <p class="mut" style="margin: 0;">{ "Consultas SQL guardadas en el servidor. Haz click en cualquiera para abrirla en el editor." }</p>
                </div>
                <button
                    onclick={{
                        let tick = tick.clone();
                        Callback::from(move |_| tick.set(*tick + 1))
                    }}
                >
                    { icon_refresh(14) }
                    <span>{ "Actualizar" }</span>
                </button>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert alert-err" style="margin-bottom: 12px;">{ err }</div> }
            } else { html! {} } }

            <div class="card" style="overflow-x: auto;">
                <table>
                    <thead>
                        <tr>
                            <th>{ "Consulta" }</th>
                            <th>{ "Carpeta" }</th>
                            <th>{ "Descripción" }</th>
                            <th>{ "Última modificación" }</th>
                            <th style="width: 60px;"></th>
                        </tr>
                    </thead>
                    <tbody>
                        { if *loading {
                            html! {
                                <tr><td colspan="5" class="mut">{ "Cargando consultas guardadas…" }</td></tr>
                            }
                        } else if items.is_empty() {
                            html! {
                                <tr><td colspan="5" class="mut">{ "Aún no tienes consultas guardadas. Guárdalas desde el SQL Editor." }</td></tr>
                            }
                        } else {
                            html! {
                                <>
                                    { for items.iter().map(|q| {
                                        let sql_c = q.sql.clone();
                                        let title_c = if q.name.to_lowercase().ends_with(".sql") {
                                            q.name.clone()
                                        } else {
                                            format!("{}.sql", q.name)
                                        };
                                        let open_cb = props.on_open_sql.reform(move |_| (sql_c.clone(), title_c.clone()));
                                        let qid = q.id;
                                        let qname = q.name.clone();
                                        let tick_c = tick.clone();
                                        let on_notify = props.on_notify.clone();
                                        let on_del = Callback::from(move |e: MouseEvent| {
                                            e.stop_propagation();
                                            let tick_c = tick_c.clone();
                                            let on_notify = on_notify.clone();
                                            let qname = qname.clone();
                                            spawn_local(async move {
                                                match api::delete_saved_query(qid).await {
                                                    Ok(_) => {
                                                        tick_c.set(*tick_c + 1);
                                                        on_notify.emit(format!("Consulta '{qname}' eliminada."));
                                                    }
                                                    Err(err) => on_notify.emit(format!("Error al eliminar: {err}")),
                                                }
                                            });
                                        });
                                        html! {
                                            <tr class="k" onclick={open_cb}>
                                                <td>
                                                    <span class="row" style="gap: 7px;">
                                                        <span class="sq">{ "SQL" }</span>
                                                        <span style="font-weight: 500;">{ &q.name }</span>
                                                    </span>
                                                </td>
                                                <td class="mut">{ if q.folder.is_empty() { "General" } else { &q.folder } }</td>
                                                <td class="mut truncate" style="max-width: 280px;">{ if q.description.is_empty() { "—" } else { &q.description } }</td>
                                                <td class="mut">{ &q.updated_at }</td>
                                                <td style="text-align: right;">
                                                    <button class="g icon-only" title="Eliminar" onclick={on_del}>
                                                        { icon_trash(14) }
                                                    </button>
                                                </td>
                                            </tr>
                                        }
                                    }) }
                                </>
                            }
                        } }
                    </tbody>
                </table>
            </div>
        </div>
    }
}
