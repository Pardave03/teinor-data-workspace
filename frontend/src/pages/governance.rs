use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::api;
use crate::models::{
    AgentRecord, AutomationRecord, AutomationRunResponse, CatalogEntry, DatabaseTreeResponse,
    MlModelRecord, NavSection, RbacRoleRecord, SavedQueryRecord,
};

#[derive(Properties, PartialEq)]
pub struct CatalogPageProps {
    pub active_role: String,
    pub on_open_table: Callback<(String, String)>,
    pub on_notify: Callback<String>,
}

#[function_component(CatalogPage)]
pub fn catalog_page(props: &CatalogPageProps) -> Html {
    let entries = use_state(Vec::<CatalogEntry>::new);
    let editing = use_state(|| None::<String>);
    let edit_desc = use_state(String::new);
    let error = use_state(|| None::<String>);
    let tick = use_state(|| 0u32);

    {
        let entries = entries.clone();
        let t = *tick;
        use_effect_with(t, move |_| {
            spawn_local(async move {
                if let Ok(list) = api::get_catalog().await {
                    entries.set(list);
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
                        <h1 class="page-title">{ "Horizon Catalog · Metadatos" }</h1>
                        <span class="pill pill-ok">{ "Persistente en SQLite" }</span>
                    </div>
                    <p class="page-desc">{ "Documentación, propietario y conteo real de todas las tablas registradas." }</p>
                </div>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            <div class="card">
                <div class="table-wrap">
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>{ "Esquema" }</th>
                                <th>{ "Tabla" }</th>
                                <th>{ "Filas" }</th>
                                <th>{ "Owner" }</th>
                                <th>{ "Descripción" }</th>
                                <th>{ "Acción" }</th>
                            </tr>
                        </thead>
                        <tbody>
                            { for entries.iter().map(|e| {
                                let is_ed = editing.as_deref() == Some(e.table_name.as_str());
                                let sc = e.schema_name.clone();
                                let tb = e.table_name.clone();
                                let open_cb = props.on_open_table.reform(move |_| (sc.clone(), tb.clone()));

                                let start_ed = {
                                    let editing = editing.clone();
                                    let edit_desc = edit_desc.clone();
                                    let tn = e.table_name.clone();
                                    let desc = e.description.clone();
                                    Callback::from(move |_| {
                                        editing.set(Some(tn.clone()));
                                        edit_desc.set(desc.clone());
                                    })
                                };

                                let save_ed = {
                                    let tn = e.table_name.clone();
                                    let desc = (*edit_desc).clone();
                                    let role = props.active_role.clone();
                                    let editing = editing.clone();
                                    let error = error.clone();
                                    let tick = tick.clone();
                                    let on_notify = props.on_notify.clone();
                                    Callback::from(move |_| {
                                        let tn = tn.clone();
                                        let desc = desc.clone();
                                        let role = role.clone();
                                        let editing = editing.clone();
                                        let error = error.clone();
                                        let tick = tick.clone();
                                        let on_notify = on_notify.clone();
                                        spawn_local(async move {
                                            error.set(None);
                                            match api::update_catalog(&tn, &desc, &role, &role).await {
                                                Ok(_) => {
                                                    editing.set(None);
                                                    tick.set(*tick + 1);
                                                    on_notify.emit(format!("Metadatos guardados para {tn}."));
                                                }
                                                Err(err) => error.set(Some(err)),
                                            }
                                        });
                                    })
                                };

                                html! {
                                    <tr>
                                        <td><span class="pill pill-muted">{ &e.schema_name }</span></td>
                                        <td class="mono" style="font-weight: 600;">{ &e.table_name }</td>
                                        <td>{ e.row_count }</td>
                                        <td><span class="pill pill-brand">{ &e.owner }</span></td>
                                        <td style="min-width: 240px; white-space: normal;">
                                            { if is_ed {
                                                html! {
                                                    <div class="row-gap">
                                                        <input class="input" style="padding: 4px 8px; font-size: 12px;" value={(*edit_desc).clone()} oninput={{
                                                            let edit_desc = edit_desc.clone();
                                                            Callback::from(move |ev: InputEvent| {
                                                                if let Some(el) = ev.target_dyn_into::<HtmlInputElement>() {
                                                                    edit_desc.set(el.value());
                                                                }
                                                            })
                                                        }} />
                                                        <button class="btn btn-primary" style="padding: 4px 9px; font-size: 11.5px;" onclick={save_ed}>{ "Guardar" }</button>
                                                    </div>
                                                }
                                            } else {
                                                html! { <span>{ if e.description.is_empty() { "—" } else { &e.description } }</span> }
                                            } }
                                        </td>
                                        <td>
                                            <div class="row-gap" style="gap: 4px;">
                                                <button class="btn" style="padding: 3px 8px; font-size: 11.5px;" onclick={open_cb}>{ "Abrir" }</button>
                                                <button class="btn btn-soft" style="padding: 3px 8px; font-size: 11.5px;" onclick={start_ed}>{ "Editar" }</button>
                                            </div>
                                        </td>
                                    </tr>
                                }
                            }) }
                        </tbody>
                    </table>
                </div>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct GovernancePageProps {
    pub active_role: String,
    pub on_change_role: Callback<String>,
}

#[function_component(GovernancePage)]
pub fn governance_page(props: &GovernancePageProps) -> Html {
    let roles = use_state(Vec::<RbacRoleRecord>::new);
    {
        let roles = roles.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(list) = api::get_roles().await {
                    roles.set(list);
                }
            });
            || ()
        });
    }

    let badge = |allowed: bool| {
        if allowed {
            html! { <span class="pill pill-ok">{ "Permitido" }</span> }
        } else {
            html! { <span class="pill pill-err">{ "Bloqueado (403)" }</span> }
        }
    };

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "Horizon Governance & RBAC" }</h1>
                        <span class="pill pill-brand">{ format!("Rol activo: {}", props.active_role) }</span>
                    </div>
                    <p class="page-desc">{ "Matriz de roles y permisos disponibles en el backend FastAPI. Cambia el rol activo para revisar las capacidades de cada perfil." }</p>
                </div>
            </div>

            <div class="card">
                <div class="table-wrap">
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>{ "Rol" }</th>
                                <th>{ "Carga CSV / Time Travel" }</th>
                                <th>{ "Pipelines / Clones" }</th>
                                <th>{ "SQL / Agentes IA" }</th>
                                <th>{ "Gobierno" }</th>
                                <th>{ "Acción" }</th>
                            </tr>
                        </thead>
                        <tbody>
                            { for roles.iter().map(|r| {
                                let is_cur = r.name == props.active_role;
                                let rname = r.name.clone();
                                let cb = props.on_change_role.reform(move |_| rname.clone());
                                html! {
                                    <tr>
                                        <td>
                                            <div class="mono" style="font-weight: 700;">{ &r.name }</div>
                                            <div class="kpi-hint" style="white-space: normal; max-width: 280px;">{ &r.description }</div>
                                        </td>
                                        <td>{ badge(r.can_upload) }</td>
                                        <td>{ badge(r.can_run_pipelines) }</td>
                                        <td>{ badge(r.can_execute_sql) }</td>
                                        <td>{ badge(r.can_manage_governance) }</td>
                                        <td>
                                            { if is_cur {
                                                html! { <span class="pill pill-brand">{ "Activo" }</span> }
                                            } else {
                                                html! { <button class="btn" style="padding: 4px 10px; font-size: 11.5px;" onclick={cb}>{ "Asumir rol" }</button> }
                                            } }
                                        </td>
                                    </tr>
                                }
                            }) }
                        </tbody>
                    </table>
                </div>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct AutomationsPageProps {
    pub on_notify: Callback<String>,
}

#[function_component(AutomationsPage)]
pub fn automations_page(props: &AutomationsPageProps) -> Html {
    let items = use_state(Vec::<AutomationRecord>::new);
    let last_run = use_state(|| None::<AutomationRunResponse>);
    let running_id = use_state(|| None::<i64>);
    let tick = use_state(|| 0u32);

    {
        let items = items.clone();
        let t = *tick;
        use_effect_with(t, move |_| {
            spawn_local(async move {
                if let Ok(list) = api::get_automations().await {
                    items.set(list);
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
                        <h1 class="page-title">{ "Automations (estilo Snowflake CoCo)" }</h1>
                        <span class="pill pill-ok">{ "Ejecución real en SQLite" }</span>
                    </div>
                    <p class="page-desc">{ "Auditorías automatizadas de briefing diario, duplicados, monitoreo de volumen y rendimiento SQL." }</p>
                </div>
            </div>

            { if let Some(res) = (*last_run).as_ref() {
                html! {
                    <div class="card">
                        <div class="card-header">
                            <span>{ format!("Reporte: {}", res.name) }</span>
                            <span class="pill pill-ok">{ &res.executed_at }</span>
                        </div>
                        <div class="card-body" style="display: flex; flex-direction: column; gap: 8px;">
                            <div style="font-weight: 600;">{ &res.summary }</div>
                            { for res.details.iter().map(|d| html! {
                                <div class="mono" style="font-size: 12px; padding: 6px 10px; border-radius: 6px; background: var(--bg-subtle);">{ d }</div>
                            }) }
                        </div>
                    </div>
                }
            } else { html! {} } }

            <div class="grid-2">
                { for items.iter().map(|a| {
                    let aid = a.id;
                    let is_run = *running_id == Some(aid);
                    let run_c = running_id.clone();
                    let last_c = last_run.clone();
                    let tick_c = tick.clone();
                    let notify_c = props.on_notify.clone();
                    let cb = Callback::from(move |_| {
                        let run_c = run_c.clone();
                        let last_c = last_c.clone();
                        let tick_c = tick_c.clone();
                        let notify_c = notify_c.clone();
                        spawn_local(async move {
                            run_c.set(Some(aid));
                            if let Ok(res) = api::run_automation(aid).await {
                                notify_c.emit(format!("Automatización '{}' completada.", res.name));
                                last_c.set(Some(res));
                                tick_c.set(*tick_c + 1);
                            }
                            run_c.set(None);
                        });
                    });
                    html! {
                        <div class="card">
                            <div class="card-header">
                                <span>{ &a.name }</span>
                                <span class="pill pill-muted">{ &a.schedule }</span>
                            </div>
                            <div class="card-body" style="display: flex; flex-direction: column; gap: 10px;">
                                <div class="kpi-hint">{ &a.description }</div>
                                { if let Some(res) = &a.last_result {
                                    html! { <div style="font-size: 12px; padding: 7px 10px; border-radius: 6px; background: var(--bg-subtle);">{ res }</div> }
                                } else { html! {} } }
                                <div class="row-between">
                                    <span class="kpi-hint">{ a.last_run_at.as_deref().map(|d| format!("Última corrida: {d}")).unwrap_or_else(|| "Sin ejecutar aún".into()) }</span>
                                    <button class="btn btn-primary" style="padding: 5px 11px; font-size: 12px;" disabled={is_run} onclick={cb}>
                                        { if is_run { "Ejecutando..." } else { "▶ Ejecutar ahora" } }
                                    </button>
                                </div>
                            </div>
                        </div>
                    }
                }) }
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct SavedQueriesProps {
    pub on_open_sql: Callback<(String, String)>,
    pub on_notify: Callback<String>,
}

#[function_component(SavedQueriesPage)]
pub fn saved_queries_page(props: &SavedQueriesProps) -> Html {
    let queries = use_state(Vec::<SavedQueryRecord>::new);
    let tick = use_state(|| 0u32);

    {
        let queries = queries.clone();
        let t = *tick;
        use_effect_with(t, move |_| {
            spawn_local(async move {
                if let Ok(list) = api::get_saved_queries().await {
                    queries.set(list);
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
                        <h1 class="page-title">{ "Saved Queries" }</h1>
                        <span class="pill pill-ok">{ "Persistente en SQLite" }</span>
                    </div>
                    <p class="page-desc">{ "Biblioteca centralizada de consultas SQL guardadas en SQLite mediante FastAPI." }</p>
                </div>
            </div>

            <div class="grid-2">
                { for queries.iter().map(|q| {
                    let sql = q.sql.clone();
                    let name = q.name.clone();
                    let open_cb = props.on_open_sql.reform(move |_| (sql.clone(), name.clone()));
                    let qid = q.id;
                    let tick_c = tick.clone();
                    let notify_c = props.on_notify.clone();
                    html! {
                        <div class="card">
                            <div class="card-header">
                                <span class="mono">{ &q.name }</span>
                                <div class="row-gap" style="gap: 4px;">
                                    <span class="pill pill-muted">{ &q.folder }</span>
                                    <button class="btn btn-soft" style="padding: 3px 9px; font-size: 11.5px;" onclick={open_cb}>{ "Abrir SQL" }</button>
                                    <button class="btn btn-danger" style="padding: 3px 7px;" onclick={Callback::from(move |_| {
                                        let tick_c = tick_c.clone();
                                        let notify_c = notify_c.clone();
                                        spawn_local(async move {
                                            if api::delete_saved_query(qid).await.is_ok() {
                                                tick_c.set(*tick_c + 1);
                                                notify_c.emit("Consulta eliminada.".to_string());
                                            }
                                        });
                                    })}>{ "×" }</button>
                                </div>
                            </div>
                            <div class="card-body">
                                <div class="kpi-hint" style="margin-bottom: 8px;">{ &q.description }</div>
                                <pre class="mono" style="margin: 0; padding: 10px; border-radius: 7px; background: var(--code-bg); color: var(--code-text); font-size: 11.5px; overflow-x: auto;">{ &q.sql }</pre>
                            </div>
                        </div>
                    }
                }) }
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct SearchPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub on_open_table: Callback<(String, String)>,
    pub on_open_sql: Callback<(String, String)>,
    pub on_navigate: Callback<NavSection>,
}

#[function_component(SearchPage)]
pub fn search_page(props: &SearchPageProps) -> Html {
    let q = use_state(String::new);
    let saved = use_state(Vec::<SavedQueryRecord>::new);
    let agents = use_state(Vec::<AgentRecord>::new);
    let models = use_state(Vec::<MlModelRecord>::new);

    {
        let saved = saved.clone();
        let agents = agents.clone();
        let models = models.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(s) = api::get_saved_queries().await { saved.set(s); }
                if let Ok(a) = api::get_agents().await { agents.set(a); }
                if let Ok(m) = api::get_ml_models().await { models.set(m); }
            });
            || ()
        });
    }

    let term = q.trim().to_lowercase();
    let tables: Vec<(String, String)> = props
        .db_tree
        .as_ref()
        .map(DatabaseTreeResponse::all_qualified)
        .unwrap_or_default()
        .into_iter()
        .filter(|(s, t)| term.is_empty() || s.to_lowercase().contains(&term) || t.to_lowercase().contains(&term))
        .collect();

    let queries: Vec<&SavedQueryRecord> = saved
        .iter()
        .filter(|i| term.is_empty() || i.name.to_lowercase().contains(&term) || i.sql.to_lowercase().contains(&term))
        .collect();

    let ag_list: Vec<&AgentRecord> = agents
        .iter()
        .filter(|a| term.is_empty() || a.name.to_lowercase().contains(&term))
        .collect();

    let ml_list: Vec<&MlModelRecord> = models
        .iter()
        .filter(|m| term.is_empty() || m.name.to_lowercase().contains(&term))
        .collect();

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <h1 class="page-title">{ "Universal Search (Horizon Catalog)" }</h1>
                    <p class="page-desc">{ "Busca tablas, consultas guardadas, agentes IA y modelos ML desde SQLite." }</p>
                </div>
            </div>

            <input
                class="input"
                type="text"
                placeholder="Buscar en todo el workspace..."
                value={(*q).clone()}
                oninput={{
                    let q = q.clone();
                    Callback::from(move |e: InputEvent| {
                        if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                            q.set(el.value());
                        }
                    })
                }}
            />

            <div class="grid-2">
                <div class="card">
                    <div class="card-header"><span>{ format!("Tablas ({})", tables.len()) }</span></div>
                    <div class="card-body">
                        { for tables.into_iter().map(|(s, t)| {
                            let lbl = format!("{s}.{t}");
                            let cb = props.on_open_table.reform(move |_| (s.clone(), t.clone()));
                            html! { <button class="nav-item" onclick={cb}><span class="mono">{ lbl }</span></button> }
                        }) }
                    </div>
                </div>
                <div class="card">
                    <div class="card-header"><span>{ format!("Saved Queries ({})", queries.len()) }</span></div>
                    <div class="card-body">
                        { for queries.into_iter().map(|item| {
                            let sql = item.sql.clone();
                            let name = item.name.clone();
                            let cb = props.on_open_sql.reform(move |_| (sql.clone(), name.clone()));
                            html! { <button class="nav-item" onclick={cb}><span class="mono">{ &item.name }</span></button> }
                        }) }
                    </div>
                </div>
                <div class="card">
                    <div class="card-header"><span>{ format!("Agentes IA ({})", ag_list.len()) }</span></div>
                    <div class="card-body">
                        { for ag_list.into_iter().map(|a| {
                            let cb = props.on_navigate.reform(|_| NavSection::AgentStudio);
                            html! { <button class="nav-item" onclick={cb}><span>{ &a.name }</span></button> }
                        }) }
                    </div>
                </div>
                <div class="card">
                    <div class="card-header"><span>{ format!("Modelos ML ({})", ml_list.len()) }</span></div>
                    <div class="card-body">
                        { for ml_list.into_iter().map(|m| {
                            let cb = props.on_navigate.reform(|_| NavSection::MlModels);
                            html! { <button class="nav-item" onclick={cb}><span class="mono">{ &m.name }</span></button> }
                        }) }
                    </div>
                </div>
            </div>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct SettingsPageProps {
    pub dark_mode: bool,
    pub active_role: String,
    pub on_toggle_theme: Callback<()>,
}

#[function_component(SettingsPage)]
pub fn settings_page(props: &SettingsPageProps) -> Html {
    let workspace_name = use_state(|| "TEINOR DATA WORKSPACE".to_string());
    let default_schema = use_state(|| "bronze".to_string());
    let query_limit = use_state(|| "500".to_string());
    let timezone = use_state(|| "America/Lima".to_string());
    let message = use_state(|| None::<String>);
    let loading = use_state(|| true);
    {
        let workspace_name = workspace_name.clone();
        let default_schema = default_schema.clone();
        let query_limit = query_limit.clone();
        let timezone = timezone.clone();
        let loading = loading.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(value) = api::get_workspace_settings().await {
                    if let Some(v) = value.get("workspace_name").and_then(|v| v.as_str()) { workspace_name.set(v.to_string()); }
                    if let Some(v) = value.get("default_schema").and_then(|v| v.as_str()) { default_schema.set(v.to_string()); }
                    if let Some(v) = value.get("query_row_limit").and_then(|v| v.as_str()) { query_limit.set(v.to_string()); }
                    if let Some(v) = value.get("timezone").and_then(|v| v.as_str()) { timezone.set(v.to_string()); }
                }
                loading.set(false);
            });
            || ()
        });
    }
    let on_save = {
        let workspace_name = workspace_name.clone();
        let default_schema = default_schema.clone();
        let query_limit = query_limit.clone();
        let timezone = timezone.clone();
        let message = message.clone();
        Callback::from(move |_| {
            let wn = (*workspace_name).clone();
            let ds = (*default_schema).clone();
            let ql = (*query_limit).clone();
            let tz = (*timezone).clone();
            let message = message.clone();
            spawn_local(async move {
                match api::save_workspace_settings(&wn, &ds, &ql, &tz).await {
                    Ok(_) => message.set(Some("Configuración guardada correctamente.".to_string())),
                    Err(err) => message.set(Some(format!("No se pudo guardar: {err}"))),
                }
            });
        })
    };
    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <h1 class="page-title">{ "Settings" }</h1>
                    <p class="page-desc">{ "Preferencias generales del Workspace y configuración de la sesión." }</p>
                </div>
            </div>
            <div class="card">
                <div class="card-header"><span>{ "Apariencia" }</span></div>
                <div class="card-body row-between">
                    <div>
                        <div style="font-weight: 600;">{ "Tema de la interfaz" }</div>
                        <div class="kpi-hint">{ if props.dark_mode { "Modo oscuro estilo Snowflake activo." } else { "Modo claro activo." } }</div>
                    </div>
                    <button class="btn btn-primary" onclick={props.on_toggle_theme.reform(|_| ())}>
                        { if props.dark_mode { "Cambiar a modo claro" } else { "Cambiar a modo oscuro" } }
                    </button>
                </div>
            </div>
            <div class="card">
                <div class="card-header"><span>{ "Configuración del Workspace" }</span>{if *loading {html!{<span class="pill pill-muted">{"Cargando..."}</span>}}else{html!{}}}</div>
                <div class="card-body" style="display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:14px;">
                    <label>{"Nombre del Workspace"}<input class="input" value={(*workspace_name).clone()} oninput={{let state=workspace_name.clone(); Callback::from(move |e: InputEvent| if let Some(el)=e.target_dyn_into::<HtmlInputElement>() { state.set(el.value()); })}} /></label>
                    <label>{"Esquema predeterminado"}<select class="select" value={(*default_schema).clone()} onchange={{let state=default_schema.clone(); Callback::from(move |e: Event| if let Some(el)=e.target_dyn_into::<web_sys::HtmlSelectElement>() { state.set(el.value()); })}}><option value="bronze">{"Bronze"}</option><option value="silver">{"Silver"}</option><option value="gold">{"Gold"}</option></select></label>
                    <label>{"Límite de filas SQL"}<input class="input" type="number" min="1" max="5000" value={(*query_limit).clone()} oninput={{let state=query_limit.clone(); Callback::from(move |e: InputEvent| if let Some(el)=e.target_dyn_into::<HtmlInputElement>() { state.set(el.value()); })}} /></label>
                    <label>{"Zona horaria"}<input class="input" value={(*timezone).clone()} oninput={{let state=timezone.clone(); Callback::from(move |e: InputEvent| if let Some(el)=e.target_dyn_into::<HtmlInputElement>() { state.set(el.value()); })}} /></label>
                </div>
                <div class="card-body row-between">
                    <div class="kpi-hint">{ "Las preferencias se guardan en la base de datos SQLite del backend." }</div>
                    <button class="btn btn-primary" onclick={on_save}>{"Guardar configuración"}</button>
                </div>
                {if let Some(msg)=(*message).as_ref(){html!{<div class="card-body"><div class="pill pill-ok">{msg}</div></div>}}else{html!{}}}
            </div>
            <div class="card">
                <div class="card-header"><span>{ "Arquitectura del proyecto" }</span></div>
                <div class="card-body" style="display:flex;flex-direction:column;gap:8px;font-size:13px;">
                    <div><strong>{ "Backend: " }</strong>{ "Python (FastAPI + SQLite) en http://127.0.0.1:8000" }</div>
                    <div><strong>{ "Frontend: " }</strong>{ "Rust (Yew + WebAssembly + Trunk) en http://127.0.0.1:5173" }</div>
                    <div><strong>{ "Rol activo: " }</strong><span class="mono">{ &props.active_role }</span></div>
                </div>
            </div>
        </div>
    }
}
