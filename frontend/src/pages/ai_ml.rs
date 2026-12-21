use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::api;
use crate::charts::SvgChart;
use crate::models::{
    json_cell_to_string, AgentAskResponse, AgentRecord, LabelValueItem, McpToolRecord,
    MlModelRecord, MlPredictResponse, SemanticViewItem,
};

#[derive(Clone, PartialEq)]
struct AgentMessage {
    user: bool,
    text: String,
    response: Option<AgentAskResponse>,
}

#[derive(Properties, PartialEq)]
pub struct AgentStudioProps {
    pub active_role: String,
    pub on_open_sql: Callback<(String, String)>,
    pub on_notify: Callback<String>,
}

#[function_component(AgentStudioPage)]
pub fn agent_studio_page(props: &AgentStudioProps) -> Html {
    let agents = use_state(Vec::<AgentRecord>::new);
    let semantic_views = use_state(Vec::<SemanticViewItem>::new);
    let selected_id = use_state(|| None::<i64>);
    let reload_tick = use_state(|| 0u32);
    let error = use_state(|| None::<String>);

    let chat_input = use_state(String::new);
    let asking = use_state(|| false);
    let messages = use_state(|| {
        vec![AgentMessage {
            user: false,
            text: "Haz una pregunta en lenguaje natural (ej. \"ingresos por categoría\", \"top productos\", \"evolución por fecha\" o \"resumen total\"). El agente consultará su Semantic View y ejecutará SQL real en SQLite bajo tu rol RBAC.".to_string(),
            response: None,
        }]
    });

    let modal_open = use_state(|| false);
    let new_name = use_state(String::new);
    let new_desc = use_state(String::new);
    let new_prompt = use_state(|| "Responde con SQL verificado de solo lectura.".to_string());
    let new_sv = use_state(|| "VENTAS_SEMANTIC_VIEW".to_string());

    {
        let tick = *reload_tick;
        let agents = agents.clone();
        let semantic_views = semantic_views.clone();
        let selected_id = selected_id.clone();
        use_effect_with(tick, move |_| {
            spawn_local(async move {
                if let Ok(list) = api::get_agents().await {
                    if selected_id.is_none() {
                        selected_id.set(list.first().map(|a| a.id));
                    }
                    agents.set(list);
                }
                if let Ok(svs) = api::get_semantic_views().await {
                    semantic_views.set(svs);
                }
            });
            || ()
        });
    }

    let selected = selected_id
        .and_then(|id| agents.iter().find(|a| a.id == id))
        .or_else(|| agents.first())
        .cloned();

    let on_ask = {
        let chat_input = chat_input.clone();
        let messages = messages.clone();
        let asking = asking.clone();
        let error = error.clone();
        let role = props.active_role.clone();
        let selected_agent_id = selected.as_ref().map(|a| a.id);
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let q = chat_input.trim().to_string();
            let Some(aid) = selected_agent_id else { return };
            if q.is_empty() {
                return;
            }
            let mut next = (*messages).clone();
            next.push(AgentMessage { user: true, text: q.clone(), response: None });
            messages.set(next);
            chat_input.set(String::new());

            let messages = messages.clone();
            let asking = asking.clone();
            let error = error.clone();
            let role = role.clone();
            spawn_local(async move {
                asking.set(true);
                error.set(None);
                match api::ask_agent(aid, &q, &role).await {
                    Ok(res) => {
                        let mut updated = (*messages).clone();
                        let ans = res.answer.clone();
                        updated.push(AgentMessage {
                            user: false,
                            text: ans,
                            response: Some(res),
                        });
                        messages.set(updated);
                    }
                    Err(err) => error.set(Some(err)),
                }
                asking.set(false);
            });
        })
    };

    let on_create = {
        let new_name = new_name.clone();
        let new_desc = new_desc.clone();
        let new_prompt = new_prompt.clone();
        let new_sv = new_sv.clone();
        let modal_open = modal_open.clone();
        let reload_tick = reload_tick.clone();
        let error = error.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let n = (*new_name).clone();
            let d = (*new_desc).clone();
            let p = (*new_prompt).clone();
            let sv = (*new_sv).clone();
            let modal_open = modal_open.clone();
            let reload_tick = reload_tick.clone();
            let error = error.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                error.set(None);
                match api::create_agent(&n, &d, &p, &sv).await {
                    Ok(ag) => {
                        modal_open.set(false);
                        reload_tick.set(*reload_tick + 1);
                        on_notify.emit(format!("Agente '{}' guardado en SQLite.", ag.name));
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        })
    };

    let quick_questions = [
        "Resumen total de ventas e ingresos",
        "Ingresos por categoría",
        "Top productos más vendidos",
        "Evolución por fecha",
    ];

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "AI · Agent Studio (Cortex Analyst)" }</h1>
                        <span class="pill pill-ok">{ "Ejecución SQL real en Rust" }</span>
                        <span class="pill pill-brand">{ format!("Rol: {}", props.active_role) }</span>
                    </div>
                    <p class="page-desc">{ "Agentes persistentes en SQLite que consultan Semantic Views y ejecutan SQL gobernado real." }</p>
                </div>
                <button class="btn btn-primary" onclick={{
                    let modal_open = modal_open.clone();
                    Callback::from(move |_| modal_open.set(true))
                }}>{ "+ Crear agente" }</button>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            <div class="split-layout">
                <div class="card">
                    <div class="card-header"><span>{ format!("Agentes ({})", agents.len()) }</span></div>
                    <div>
                        { for agents.iter().map(|ag| {
                            let is_sel = selected.as_ref().map(|s| s.id == ag.id).unwrap_or(false);
                            let aid = ag.id;
                            let sel_c = selected_id.clone();
                            let tick_c = reload_tick.clone();
                            let notify_c = props.on_notify.clone();
                            html! {
                                <div
                                    onclick={Callback::from(move |_| sel_c.set(Some(aid)))}
                                    style={format!(
                                        "padding: 12px 14px; border-bottom: 1px solid var(--border); cursor: pointer; background: {};",
                                        if is_sel { "var(--brand-soft)" } else { "transparent" }
                                    )}
                                >
                                    <div class="row-between">
                                        <strong style="font-size: 13px;">{ &ag.name }</strong>
                                        <button
                                            class="btn btn-danger"
                                            style="padding: 2px 6px; font-size: 11px;"
                                            onclick={Callback::from(move |e: MouseEvent| {
                                                e.stop_propagation();
                                                let tick_c = tick_c.clone();
                                                let notify_c = notify_c.clone();
                                                spawn_local(async move {
                                                    if api::delete_agent(aid).await.is_ok() {
                                                        tick_c.set(*tick_c + 1);
                                                        notify_c.emit("Agente eliminado.".to_string());
                                                    }
                                                });
                                            })}
                                        >{ "×" }</button>
                                    </div>
                                    <div class="kpi-hint" style="margin-top: 4px;">{ &ag.description }</div>
                                    <div style="margin-top: 6px;"><span class="pill pill-muted mono">{ &ag.semantic_view }</span></div>
                                </div>
                            }
                        }) }
                    </div>
                </div>

                <div style="display: flex; flex-direction: column; gap: 14px;">
                    { if let Some(ag) = &selected {
                        html! {
                            <div class="card">
                                <div class="card-body" style="display: flex; flex-direction: column; gap: 8px;">
                                    <div class="row-between">
                                        <div>
                                            <div style="font-weight: 700; font-size: 15px;">{ &ag.name }</div>
                                            <div class="kpi-hint">{ format!("{} · Semantic View: {}", ag.model, ag.semantic_view) }</div>
                                        </div>
                                        <span class="pill pill-ok">{ "Conectado a SQLite" }</span>
                                    </div>
                                    <div class="row-gap">
                                        { for ag.tools.iter().map(|t| html! { <span class="pill pill-brand mono">{ t }</span> }) }
                                    </div>
                                </div>
                            </div>
                        }
                    } else { html! {} } }

                    <div class="row-gap">
                        { for quick_questions.iter().map(|q| {
                            let q_s = (*q).to_string();
                            let ci = chat_input.clone();
                            html! {
                                <button class="btn" style="padding: 4px 10px; font-size: 11.5px;" onclick={Callback::from(move |_| ci.set(q_s.clone()))}>{ *q }</button>
                            }
                        }) }
                    </div>

                    <div class="card chat-box" style="height: 430px;">
                        <div class="card-header">
                            <span>{ "Consola del Agente (SQL gobernado en vivo)" }</span>
                            { if *asking { html! { <span class="pill pill-brand">{ "Consultando SQLite..." }</span> } } else { html! {} } }
                        </div>
                        <div class="chat-messages">
                            { for messages.iter().map(|m| {
                                let cls = if m.user { "chat-bubble user" } else { "chat-bubble assistant" };
                                html! {
                                    <div class={cls}>
                                        <div>{ &m.text }</div>
                                        { if let Some(res) = &m.response {
                                            let sql_c = res.executed_sql.clone();
                                            let open_cb = props.on_open_sql.reform(move |_| (sql_c.clone(), "agent_verified.sql".to_string()));
                                            html! {
                                                <div style="margin-top: 10px; display: flex; flex-direction: column; gap: 8px;">
                                                    <div class="row-gap">
                                                        <span class="pill pill-ok">{ format!("{:.2} ms", res.duration_ms) }</span>
                                                        <span class="pill pill-muted">{ format!("Rol: {}", res.role_used) }</span>
                                                        { for res.tools_used.iter().map(|t| html! { <span class="pill pill-brand mono">{ t }</span> }) }
                                                    </div>
                                                    <pre class="mono" style="margin: 0; padding: 8px 10px; border-radius: 7px; background: var(--code-bg); color: var(--code-text); font-size: 11.5px; overflow-x: auto;">{ &res.executed_sql }</pre>
                                                    { if !res.rows.is_empty() {
                                                        html! {
                                                            <div class="table-wrap" style="border: 1px solid var(--border); border-radius: 6px; background: var(--bg-surface);">
                                                                <table class="data-table">
                                                                    <thead><tr>{ for res.columns.iter().map(|c| html! { <th>{ c }</th> }) }</tr></thead>
                                                                    <tbody>
                                                                        { for res.rows.iter().take(8).map(|r| html! {
                                                                            <tr>{ for r.iter().map(|v| html! { <td class="mono">{ json_cell_to_string(v) }</td> }) }</tr>
                                                                        }) }
                                                                    </tbody>
                                                                </table>
                                                            </div>
                                                        }
                                                    } else { html! {} } }
                                                    <div>
                                                        <button class="btn" style="padding: 4px 10px; font-size: 11.5px;" onclick={open_cb}>{ "Abrir SQL en Worksheets" }</button>
                                                    </div>
                                                </div>
                                            }
                                        } else { html! {} } }
                                    </div>
                                }
                            }) }
                        </div>
                        <form class="chat-form" onsubmit={on_ask}>
                            <input
                                class="input"
                                type="text"
                                placeholder="Pregunta al agente sobre tus datos..."
                                value={(*chat_input).clone()}
                                oninput={{
                                    let ci = chat_input.clone();
                                    Callback::from(move |e: InputEvent| {
                                        if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                            ci.set(el.value());
                                        }
                                    })
                                }}
                            />
                            <button class="btn btn-primary" type="submit" disabled={*asking}>{ "Ejecutar" }</button>
                        </form>
                    </div>
                </div>
            </div>

            { if *modal_open {
                html! {
                    <div class="modal-backdrop" onclick={{
                        let modal_open = modal_open.clone();
                        Callback::from(move |_| modal_open.set(false))
                    }}>
                        <form class="modal-card" onsubmit={on_create} onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}>
                            <div class="row-between">
                                <strong style="font-size: 15px;">{ "Nuevo Agente (persistido en SQLite)" }</strong>
                                <button type="button" class="icon-btn" onclick={{
                                    let modal_open = modal_open.clone();
                                    Callback::from(move |_| modal_open.set(false))
                                }}>{ "×" }</button>
                            </div>
                            <input class="input" type="text" required=true placeholder="Nombre del agente" value={(*new_name).clone()} oninput={{
                                let s = new_name.clone();
                                Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                            }} />
                            <input class="input" type="text" placeholder="Descripción" value={(*new_desc).clone()} oninput={{
                                let s = new_desc.clone();
                                Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                            }} />
                            <select class="select" value={(*new_sv).clone()} onchange={{
                                let s = new_sv.clone();
                                Callback::from(move |e: Event| { if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() { s.set(el.value()); } })
                            }}>
                                { for semantic_views.iter().map(|sv| html! { <option value={sv.name.clone()}>{ format!("{} ({})", sv.name, sv.base_table) }</option> }) }
                            </select>
                            <textarea class="textarea" rows="3" value={(*new_prompt).clone()} oninput={{
                                let s = new_prompt.clone();
                                Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() { s.set(el.value()); } })
                            }} />
                            <div class="row-gap" style="justify-content: flex-end;">
                                <button type="button" class="btn" onclick={{
                                    let modal_open = modal_open.clone();
                                    Callback::from(move |_| modal_open.set(false))
                                }}>{ "Cancelar" }</button>
                                <button type="submit" class="btn btn-primary">{ "Guardar agente" }</button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct SemanticViewsProps {
    pub active_role: String,
    pub on_notify: Callback<String>,
}

#[function_component(SemanticViewsPage)]
pub fn semantic_views_page(props: &SemanticViewsProps) -> Html {
    let items = use_state(Vec::<SemanticViewItem>::new);
    let tick = use_state(|| 0u32);
    let error = use_state(|| None::<String>);

    let name = use_state(String::new);
    let base_table = use_state(|| "ventas".to_string());
    let dims = use_state(|| "fecha, categoria, producto".to_string());
    let metrics = use_state(|| "ingresos = SUM(cantidad * precio_unitario)".to_string());

    {
        let items = items.clone();
        let t = *tick;
        use_effect_with(t, move |_| {
            spawn_local(async move {
                if let Ok(list) = api::get_semantic_views().await {
                    items.set(list);
                }
            });
            || ()
        });
    }

    let on_create = {
        let name = name.clone();
        let base_table = base_table.clone();
        let dims = dims.clone();
        let metrics = metrics.clone();
        let role = props.active_role.clone();
        let tick = tick.clone();
        let error = error.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let n = (*name).clone();
            let bt = (*base_table).clone();
            let dv: Vec<String> = dims.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            let mv: Vec<String> = metrics.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            let role = role.clone();
            let tick = tick.clone();
            let error = error.clone();
            let on_notify = on_notify.clone();
            let name_clear = name.clone();
            spawn_local(async move {
                error.set(None);
                match api::create_semantic_view(&n, &bt, "Capa semántica de negocio.", dv, mv, &role).await {
                    Ok(sv) => {
                        name_clear.set(String::new());
                        tick.set(*tick + 1);
                        on_notify.emit(format!("Semantic View '{}' creada.", sv.name));
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        })
    };

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "Semantic Views" }</h1>
                        <span class="pill pill-ok">{ "Capa Semántica SQLite" }</span>
                    </div>
                    <p class="page-desc">{ "Define dimensiones y métricas oficiales de negocio que consumen tus agentes IA y dashboards." }</p>
                </div>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            <form class="card" onsubmit={on_create}>
                <div class="card-header"><span>{ "Nueva Semantic View" }</span></div>
                <div class="card-body grid-2">
                    <input class="input mono" type="text" required=true placeholder="Nombre (ej. FINANZAS_SEMANTIC_VIEW)" value={(*name).clone()} oninput={{
                        let s = name.clone();
                        Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                    }} />
                    <input class="input mono" type="text" required=true placeholder="Tabla base (ej. ventas)" value={(*base_table).clone()} oninput={{
                        let s = base_table.clone();
                        Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                    }} />
                    <input class="input" type="text" placeholder="Dimensiones (separadas por coma)" value={(*dims).clone()} oninput={{
                        let s = dims.clone();
                        Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                    }} />
                    <input class="input" type="text" placeholder="Métricas (separadas por coma)" value={(*metrics).clone()} oninput={{
                        let s = metrics.clone();
                        Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                    }} />
                    <div><button class="btn btn-primary" type="submit">{ "+ Crear Semantic View" }</button></div>
                </div>
            </form>

            <div class="grid-2">
                { for items.iter().map(|sv| {
                    let id = sv.id;
                    let tick_c = tick.clone();
                    html! {
                        <div class="card">
                            <div class="card-header">
                                <span class="mono">{ &sv.name }</span>
                                <div class="row-gap">
                                    <span class="pill pill-brand mono">{ format!("base: {}", sv.base_table) }</span>
                                    <button class="btn btn-danger" style="padding: 2px 7px;" onclick={Callback::from(move |_| {
                                        let tick_c = tick_c.clone();
                                        spawn_local(async move {
                                            if api::delete_semantic_view(id).await.is_ok() {
                                                tick_c.set(*tick_c + 1);
                                            }
                                        });
                                    })}>{ "×" }</button>
                                </div>
                            </div>
                            <div class="card-body" style="display: flex; flex-direction: column; gap: 10px;">
                                <div class="kpi-hint">{ &sv.description }</div>
                                <div>
                                    <div style="font-size: 11px; font-weight: 700; color: var(--text-muted); margin-bottom: 4px;">{ "DIMENSIONES" }</div>
                                    <div class="row-gap">{ for sv.dimensions.iter().map(|d| html! { <span class="pill pill-muted mono">{ d }</span> }) }</div>
                                </div>
                                <div>
                                    <div style="font-size: 11px; font-weight: 700; color: var(--text-muted); margin-bottom: 4px;">{ "MÉTRICAS OFICIALES" }</div>
                                    <div class="row-gap">{ for sv.metrics.iter().map(|m| html! { <span class="pill pill-ok mono">{ m }</span> }) }</div>
                                </div>
                            </div>
                        </div>
                    }
                }) }
            </div>
        </div>
    }
}

#[function_component(McpToolsPage)]
pub fn mcp_tools_page() -> Html {
    let tools = use_state(Vec::<McpToolRecord>::new);
    {
        let tools = tools.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(list) = api::get_mcp_tools().await {
                    tools.set(list);
                }
            });
            || ()
        });
    }

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "MCP & Tools" }</h1>
                        <span class="pill pill-ok">{ "Herramientas gobernadas en Rust" }</span>
                    </div>
                    <p class="page-desc">{ "Registro de herramientas expuestas por el backend Rust para agentes IA y clientes MCP." }</p>
                </div>
            </div>

            <div class="grid-2">
                { for tools.iter().map(|t| html! {
                    <div class="card">
                        <div class="card-header">
                            <span class="mono">{ &t.name }</span>
                            <div class="row-gap">
                                <span class="pill pill-muted">{ &t.category }</span>
                                <span class="pill pill-ok">{ &t.status }</span>
                            </div>
                        </div>
                        <div class="card-body" style="display: flex; flex-direction: column; gap: 8px;">
                            <div class="kpi-hint">{ &t.description }</div>
                            <pre class="mono" style="margin: 0; padding: 8px 10px; border-radius: 7px; background: var(--bg-subtle); font-size: 11.5px; overflow-x: auto;">{ &t.input_schema }</pre>
                        </div>
                    </div>
                }) }
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct MlModelsProps {
    pub active_role: String,
    pub on_notify: Callback<String>,
}

#[function_component(MlModelsPage)]
pub fn ml_models_page(props: &MlModelsProps) -> Html {
    let models = use_state(Vec::<MlModelRecord>::new);
    let prediction = use_state(|| None::<MlPredictResponse>);
    let scoring_id = use_state(|| None::<i64>);
    let error = use_state(|| None::<String>);
    let tick = use_state(|| 0u32);

    let name = use_state(String::new);
    let task = use_state(|| "Deteccion de anomalias (Z-Score)".to_string());
    let table = use_state(|| "ventas".to_string());
    let col = use_state(|| "precio_unitario".to_string());

    {
        let models = models.clone();
        let t = *tick;
        use_effect_with(t, move |_| {
            spawn_local(async move {
                if let Ok(list) = api::get_ml_models().await {
                    models.set(list);
                }
            });
            || ()
        });
    }

    let on_create = {
        let name = name.clone();
        let task = task.clone();
        let table = table.clone();
        let col = col.clone();
        let role = props.active_role.clone();
        let tick = tick.clone();
        let error = error.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let n = (*name).clone();
            let tk = (*task).clone();
            let tb = (*table).clone();
            let cl = (*col).clone();
            let role = role.clone();
            let tick = tick.clone();
            let error = error.clone();
            let on_notify = on_notify.clone();
            let name_clear = name.clone();
            spawn_local(async move {
                error.set(None);
                match api::create_ml_model(&n, &tk, &tb, &cl, &role).await {
                    Ok(m) => {
                        name_clear.set(String::new());
                        tick.set(*tick + 1);
                        on_notify.emit(format!("Modelo '{}' registrado en SQLite.", m.name));
                    }
                    Err(e) => error.set(Some(e)),
                }
            });
        })
    };

    let score_chart_data: Vec<LabelValueItem> = prediction
        .as_ref()
        .map(|p| {
            p.predictions
                .iter()
                .take(12)
                .map(|r| LabelValueItem {
                    label: r.label.clone(),
                    value: r.score.abs(),
                })
                .collect()
        })
        .unwrap_or_default();

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "Machine Learning · Model Registry & Scoring" }</h1>
                        <span class="pill pill-ok">{ "Inferencia estadística nativa en Rust" }</span>
                    </div>
                    <p class="page-desc">{ "Registra modelos y ejecuta scoring real en Rust (detección de anomalías Z-Score o proyección de demanda) sobre tus tablas." }</p>
                </div>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            <form class="card" onsubmit={on_create}>
                <div class="card-header"><span>{ "Registrar nuevo modelo en SQLite" }</span></div>
                <div class="card-body grid-4">
                    <input class="input mono" type="text" required=true placeholder="Nombre (ej. ANOMALIAS_CANTIDAD)" value={(*name).clone()} oninput={{
                        let s = name.clone();
                        Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                    }} />
                    <select class="select" value={(*task).clone()} onchange={{
                        let s = task.clone();
                        Callback::from(move |e: Event| { if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() { s.set(el.value()); } })
                    }}>
                        <option value="Deteccion de anomalias (Z-Score)">{ "Detección de anomalías (Z-Score)" }</option>
                        <option value="Proyeccion de demanda (+15% tendencia)">{ "Proyección de demanda (+15%)" }</option>
                    </select>
                    <input class="input mono" type="text" required=true placeholder="Tabla (ej. ventas)" value={(*table).clone()} oninput={{
                        let s = table.clone();
                        Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                    }} />
                    <input class="input mono" type="text" required=true placeholder="Columna numérica (ej. precio_unitario)" value={(*col).clone()} oninput={{
                        let s = col.clone();
                        Callback::from(move |e: InputEvent| { if let Some(el) = e.target_dyn_into::<HtmlInputElement>() { s.set(el.value()); } })
                    }} />
                    <div><button class="btn btn-primary" type="submit">{ "+ Registrar modelo" }</button></div>
                </div>
            </form>

            <div class="card">
                <div class="table-wrap">
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>{ "Modelo" }</th>
                                <th>{ "Tarea" }</th>
                                <th>{ "Tabla / Columna" }</th>
                                <th>{ "Motor" }</th>
                                <th>{ "Acciones" }</th>
                            </tr>
                        </thead>
                        <tbody>
                            { for models.iter().map(|m| {
                                let mid = m.id;
                                let is_scoring = *scoring_id == Some(mid);
                                let pred_c = prediction.clone();
                                let scoring_c = scoring_id.clone();
                                let err_c = error.clone();
                                let run_cb = Callback::from(move |_| {
                                    let pred_c = pred_c.clone();
                                    let scoring_c = scoring_c.clone();
                                    let err_c = err_c.clone();
                                    spawn_local(async move {
                                        scoring_c.set(Some(mid));
                                        err_c.set(None);
                                        match api::predict_ml_model(mid).await {
                                            Ok(res) => pred_c.set(Some(res)),
                                            Err(e) => err_c.set(Some(e)),
                                        }
                                        scoring_c.set(None);
                                    });
                                });
                                let tick_c = tick.clone();
                                let del_cb = Callback::from(move |_| {
                                    let tick_c = tick_c.clone();
                                    spawn_local(async move {
                                        if api::delete_ml_model(mid).await.is_ok() {
                                            tick_c.set(*tick_c + 1);
                                        }
                                    });
                                });
                                html! {
                                    <tr>
                                        <td class="mono" style="font-weight: 600;">{ &m.name }</td>
                                        <td>{ &m.task }</td>
                                        <td class="mono">{ format!("{}.{}", m.target_table, m.target_column) }</td>
                                        <td><span class="pill pill-brand">{ &m.framework }</span></td>
                                        <td>
                                            <div class="row-gap" style="gap: 6px;">
                                                <button class="btn btn-primary" style="padding: 4px 10px; font-size: 11.5px;" disabled={is_scoring} onclick={run_cb}>
                                                    { if is_scoring { "Calculando..." } else { "▶ Inferir" } }
                                                </button>
                                                <button class="btn btn-danger" style="padding: 3px 8px;" onclick={del_cb}>{ "×" }</button>
                                            </div>
                                        </td>
                                    </tr>
                                }
                            }) }
                        </tbody>
                    </table>
                </div>
            </div>

            { if let Some(res) = (*prediction).as_ref() {
                html! {
                    <>
                        <div class="alert-ok">{ &res.summary }</div>
                        <div class="grid-2">
                            <div class="card">
                                <div class="card-header">
                                    <span>{ format!("Resultados de {}", res.model_name) }</span>
                                    <span class="pill pill-muted">{ format!("μ={:.2} · σ={:.2}", res.mean, res.std_dev) }</span>
                                </div>
                                <div class="table-wrap">
                                    <table class="data-table">
                                        <thead>
                                            <tr>
                                                <th>{ "Elemento" }</th>
                                                <th>{ "Observado" }</th>
                                                <th>{ "Score / Proyección" }</th>
                                                <th>{ "Etiqueta" }</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            { for res.predictions.iter().map(|r| html! {
                                                <tr>
                                                    <td class="mono">{ &r.label }</td>
                                                    <td class="mono">{ format!("{:.2}", r.observed) }</td>
                                                    <td class="mono">{ format!("{:.2}", r.score) }</td>
                                                    <td>
                                                        <span class={if r.flag == "ANOMALIA" { "pill pill-err" } else if r.flag == "ALTA" { "pill pill-brand" } else { "pill pill-ok" }}>
                                                            { &r.flag }
                                                        </span>
                                                    </td>
                                                </tr>
                                            }) }
                                        </tbody>
                                    </table>
                                </div>
                            </div>

                            <SvgChart title={format!("Magnitud de Score ({})", res.model_name)} data={score_chart_data} />
                        </div>
                    </>
                }
            } else { html! {} } }
        </div>
    }
}
