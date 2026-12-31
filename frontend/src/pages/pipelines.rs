use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::api;
use crate::models::{LineageEdge, PipelineItem};

#[derive(Properties, PartialEq)]
pub struct PipelinesPageProps {
    pub active_role: String,
    pub on_refresh_db: Callback<()>,
    pub on_open_table: Callback<(String, String)>,
    pub on_notify: Callback<String>,
}

#[function_component(PipelinesPage)]
pub fn pipelines_page(props: &PipelinesPageProps) -> Html {
    let pipelines = use_state(Vec::<PipelineItem>::new);
    let lineage = use_state(Vec::<LineageEdge>::new);
    let loading = use_state(|| true);
    let running_id = use_state(|| None::<i64>);
    let error = use_state(|| None::<String>);
    let reload_tick = use_state(|| 0u32);

    let modal_open = use_state(|| false);
    let new_name = use_state(String::new);
    let new_src_schema = use_state(|| "bronze".to_string());
    let new_src_table = use_state(|| "ventas".to_string());
    let new_tgt_schema = use_state(|| "silver".to_string());
    let new_tgt_table = use_state(String::new);
    let new_sql = use_state(|| "SELECT * FROM ventas WHERE cantidad > 0".to_string());

    {
        let tick = *reload_tick;
        let pipelines = pipelines.clone();
        let lineage = lineage.clone();
        let loading = loading.clone();
        let error = error.clone();
        use_effect_with(tick, move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                match api::get_pipelines().await {
                    Ok(p) => pipelines.set(p),
                    Err(e) => error.set(Some(e)),
                }
                if let Ok(l) = api::get_lineage().await {
                    lineage.set(l);
                }
                loading.set(false);
            });
            || ()
        });
    }

    let on_create = {
        let new_name = new_name.clone();
        let new_src_schema = new_src_schema.clone();
        let new_src_table = new_src_table.clone();
        let new_tgt_schema = new_tgt_schema.clone();
        let new_tgt_table = new_tgt_table.clone();
        let new_sql = new_sql.clone();
        let role = props.active_role.clone();
        let modal_open = modal_open.clone();
        let error = error.clone();
        let reload_tick = reload_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let name = (*new_name).clone();
            let ss = (*new_src_schema).clone();
            let st = (*new_src_table).clone();
            let ts = (*new_tgt_schema).clone();
            let tt = (*new_tgt_table).clone();
            let sql = (*new_sql).clone();
            let role = role.clone();
            let modal_open = modal_open.clone();
            let error = error.clone();
            let reload_tick = reload_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                error.set(None);
                match api::create_pipeline(&name, &ss, &st, &ts, &tt, &sql, &role).await {
                    Ok(item) => {
                        modal_open.set(false);
                        reload_tick.set(*reload_tick + 1);
                        on_notify.emit(format!("Pipeline '{}' creado.", item.name));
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
                        <h1 class="page-title">{ "Transformation · Dynamic Tables & Lineage" }</h1>
                        <span class="pill pill-ok">{ "Ejecución real en Rust" }</span>
                        <span class="pill pill-brand">{ format!("Rol: {}", props.active_role) }</span>
                    </div>
                    <p class="page-desc">{ "Transforma datos entre capas Bronze → Silver → Gold materializando tablas reales en SQLite con snapshots y linaje." }</p>
                </div>
                <button class="btn btn-primary" onclick={{
                    let modal_open = modal_open.clone();
                    Callback::from(move |_| modal_open.set(true))
                }}>{ "+ Nuevo Pipeline" }</button>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            <div class="card">
                <div class="card-header">
                    <span>{ "Grafo de Linaje Medallion (Bronze → Silver → Gold)" }</span>
                    <span class="pill pill-muted">{ format!("{} conexiones", lineage.len()) }</span>
                </div>
                <div class="card-body" style="display: flex; flex-direction: column; gap: 10px;">
                    { for lineage.iter().map(|edge| {
                        let status_cls = match edge.status.as_str() {
                            "Success" => "pill pill-ok",
                            "Failed" => "pill pill-err",
                            _ => "pill pill-muted",
                        };
                        html! {
                            <div class="row-between" style="padding: 10px 14px; border: 1px solid var(--border); border-radius: 9px; background: var(--bg-subtle);">
                                <div class="row-gap">
                                    <span class="pill pill-warn mono">{ &edge.source }</span>
                                    <span style="color: var(--text-muted); font-weight: 700;">{ "━━▶" }</span>
                                    <span class="pill pill-brand">{ &edge.pipeline_name }</span>
                                    <span style="color: var(--text-muted); font-weight: 700;">{ "━━▶" }</span>
                                    <span class="pill pill-ok mono">{ &edge.target }</span>
                                </div>
                                <div class="row-gap">
                                    <span class="kpi-hint">{ format!("{} filas", edge.last_row_count) }</span>
                                    <span class={status_cls}>{ &edge.status }</span>
                                </div>
                            </div>
                        }
                    }) }
                </div>
            </div>

            <div style="display: flex; flex-direction: column; gap: 14px;">
                { if *loading {
                    html! { <div class="card"><div class="card-body">{ "Cargando pipelines..." }</div></div> }
                } else {
                    html! {
                        <>
                            { for pipelines.iter().map(|p| {
                                let pid = p.id;
                                let is_running = *running_id == Some(pid);
                                let role_c = props.active_role.clone();
                                let running_id_c = running_id.clone();
                                let error_c = error.clone();
                                let tick_c = reload_tick.clone();
                                let refresh_c = props.on_refresh_db.clone();
                                let notify_c = props.on_notify.clone();
                                let run_cb = Callback::from(move |_| {
                                    let role_c = role_c.clone();
                                    let running_id_c = running_id_c.clone();
                                    let error_c = error_c.clone();
                                    let tick_c = tick_c.clone();
                                    let refresh_c = refresh_c.clone();
                                    let notify_c = notify_c.clone();
                                    spawn_local(async move {
                                        running_id_c.set(Some(pid));
                                        error_c.set(None);
                                        match api::run_pipeline(pid, &role_c).await {
                                            Ok(res) => {
                                                refresh_c.emit(());
                                                tick_c.set(*tick_c + 1);
                                                notify_c.emit(format!(
                                                    "Pipeline '{}' completado: {}.{} ({} filas en {:.2} ms)",
                                                    res.pipeline_name, res.target_schema, res.target_table, res.rows_produced, res.duration_ms
                                                ));
                                            }
                                            Err(err) => error_c.set(Some(err)),
                                        }
                                        running_id_c.set(None);
                                    });
                                });

                                let ts = p.target_schema.clone();
                                let tt = p.target_table.clone();
                                let open_cb = props.on_open_table.reform(move |_| (ts.clone(), tt.clone()));

                                html! {
                                    <div class="card">
                                        <div class="card-header">
                                            <div class="row-gap">
                                                <span class="mono">{ &p.name }</span>
                                                <span class="pill pill-muted">{ &p.target_lag }</span>
                                                <span class={if p.status == "Success" { "pill pill-ok" } else if p.status == "Failed" { "pill pill-err" } else { "pill pill-muted" }}>
                                                    { &p.status }
                                                </span>
                                            </div>
                                            <div class="row-gap">
                                                { if p.status == "Success" {
                                                    html! { <button class="btn" style="padding: 4px 10px; font-size: 11.5px;" onclick={open_cb}>{ format!("Abrir {}.{}", p.target_schema, p.target_table) }</button> }
                                                } else { html! {} } }
                                                <button class="btn btn-primary" style="padding: 5px 12px; font-size: 12px;" disabled={is_running} onclick={run_cb}>
                                                    { if is_running { "Ejecutando..." } else { "▶ Ejecutar ahora" } }
                                                </button>
                                            </div>
                                        </div>
                                        <div class="card-body" style="display: flex; flex-direction: column; gap: 10px;">
                                            <div class="row-between">
                                                <span class="kpi-hint mono">{ format!("{}.{}  →  {}.{}", p.source_schema, p.source_table, p.target_schema, p.target_table) }</span>
                                                <span class="kpi-hint">
                                                    { p.last_run_at.as_deref().map(|d| format!("Última corrida: {d} ({} filas)", p.last_row_count)).unwrap_or_else(|| "Aún no ejecutado".into()) }
                                                </span>
                                            </div>
                                            <pre class="mono" style="margin: 0; padding: 10px 12px; border-radius: 7px; background: var(--code-bg); color: var(--code-text); font-size: 12px; overflow-x: auto;">{ &p.sql_query }</pre>
                                        </div>
                                    </div>
                                }
                            }) }
                        </>
                    }
                } }
            </div>

            { if *modal_open {
                html! {
                    <div class="modal-backdrop" onclick={{
                        let modal_open = modal_open.clone();
                        Callback::from(move |_| modal_open.set(false))
                    }}>
                        <form class="modal-card" onsubmit={on_create} onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}>
                            <div class="row-between">
                                <strong style="font-size: 15px;">{ "Nuevo Pipeline Medallion" }</strong>
                                <button type="button" class="icon-btn" onclick={{
                                    let modal_open = modal_open.clone();
                                    Callback::from(move |_| modal_open.set(false))
                                }}>{ "×" }</button>
                            </div>
                            <input class="input mono" type="text" required=true placeholder="Nombre (ej. gold_top_productos)" value={(*new_name).clone()} oninput={{
                                let new_name = new_name.clone();
                                Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { new_name.set(el.value()); } })
                            }} />
                            <div class="grid-2" style="gap: 8px;">
                                <select class="select" value={(*new_src_schema).clone()} onchange={{
                                    let s = new_src_schema.clone();
                                    Callback::from(move |e: Event| { if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() { s.set(el.value()); } })
                                }}>
                                    <option value="bronze">{ "Origen: bronze" }</option>
                                    <option value="silver">{ "Origen: silver" }</option>
                                </select>
                                <input class="input mono" type="text" required=true placeholder="Tabla origen (ej. ventas)" value={(*new_src_table).clone()} oninput={{
                                    let s = new_src_table.clone();
                                    Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                                }} />
                                <select class="select" value={(*new_tgt_schema).clone()} onchange={{
                                    let s = new_tgt_schema.clone();
                                    Callback::from(move |e: Event| { if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() { s.set(el.value()); } })
                                }}>
                                    <option value="silver">{ "Destino: silver" }</option>
                                    <option value="gold">{ "Destino: gold" }</option>
                                </select>
                                <input class="input mono" type="text" required=true placeholder="Tabla destino" value={(*new_tgt_table).clone()} oninput={{
                                    let s = new_tgt_table.clone();
                                    Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                                }} />
                            </div>
                            <textarea class="sql-textarea" style="min-height: 110px;" value={(*new_sql).clone()} oninput={{
                                let s = new_sql.clone();
                                Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() { s.set(el.value()); } })
                            }} />
                            <div class="row-gap" style="justify-content: flex-end;">
                                <button type="button" class="btn" onclick={{
                                    let modal_open = modal_open.clone();
                                    Callback::from(move |_| modal_open.set(false))
                                }}>{ "Cancelar" }</button>
                                <button type="submit" class="btn btn-primary">{ "Guardar pipeline" }</button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}
