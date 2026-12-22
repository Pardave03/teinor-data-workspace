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
    let roles_error = use_state(|| None::<String>);
    {
        let roles = roles.clone();
        let roles_error = roles_error.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                match api::get_roles().await {
                    Ok(list) => roles.set(list),
                    Err(err) => roles_error.set(Some(err)),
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
                    <p class="page-desc">{ "La API FastAPI actual no implementa RBAC. El selector de rol de la interfaz no cambia permisos del servidor." }</p>
                </div>
            </div>

            { if let Some(err) = (*roles_error).as_ref() { html! { <div class="alert-err">{ format!("Roles no disponibles desde el backend: {err}") }</div> } } else { html! {} } }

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
    let load_error = use_state(|| None::<String>);
    let tick = use_state(|| 0u32);

    {
        let queries = queries.clone();
        let load_error = load_error.clone();
        let t = *tick;
        use_effect_with(t, move |_| {
            spawn_local(async move {
                match api::get_saved_queries().await {
                    Ok(list) => { load_error.set(None); queries.set(list); }
                    Err(err) => load_error.set(Some(err)),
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
                    <p class="page-desc">{ "Biblioteca centralizada de consultas SQL guardadas en SQLite a través de FastAPI." }</p>
                </div>
            </div>

            { if let Some(err) = (*load_error).as_ref() { html! { <div class="alert-err">{ format!("No se pudieron cargar las consultas guardadas: {err}") }</div> } } else { html! {} } }

            <div class="grid-2">
                { for queries.iter().map(|q| {
                    let sql = q.sql.clone();
                    let name = q.name.clone();
                    let open_cb = props.on_open_sql.reform(move |_| (sql.clone(), name.clone()));
                    let qid = q.id;
                    let query_for_edit = q.clone();
                    let tick_c = tick.clone();
                    let notify_c = props.on_notify.clone();
                    let tick_edit = tick.clone();
                    let notify_edit = props.on_notify.clone();
                    let edit_query = Callback::from(move |_| {
                        let Some(window) = web_sys::window() else { return; };
                        let Ok(Some(new_name)) = window.prompt_with_message_and_default("Nombre de la consulta", &query_for_edit.name) else { return; };
                        let Ok(Some(new_sql)) = window.prompt_with_message_and_default("SQL guardado", &query_for_edit.sql) else { return; };
                        let item = query_for_edit.clone();
                        let tick_c = tick_edit.clone();
                        let notify_c = notify_edit.clone();
                        spawn_local(async move {
                            match api::update_saved_query(item.id, &new_name, &item.folder, &item.description, &new_sql).await {
                                Ok(_) => { tick_c.set(*tick_c + 1); notify_c.emit("Consulta actualizada en SQLite.".to_string()); }
                                Err(err) => notify_c.emit(format!("No se pudo actualizar: {err}")),
                            }
                        });
                    });
                    html! {
                        <div class="card">
                            <div class="card-header">
                                <span class="mono">{ &q.name }</span>
                                <div class="row-gap" style="gap: 4px;">
                                    <span class="pill pill-muted">{ &q.folder }</span>
                                    <button class="btn btn-soft" style="padding: 3px 9px; font-size: 11.5px;" onclick={open_cb}>{ "Abrir SQL" }</button>
                                    <button class="btn" style="padding: 3px 9px; font-size: 11.5px;" onclick={edit_query}>{ "Editar" }</button>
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
    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <h1 class="page-title">{ "Settings" }</h1>
                    <p class="page-desc">{ "Configuración general de TEINOR DATA WORKSPACE (100% Rust)." }</p>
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
                <div class="card-header"><span>{ "Arquitectura inspirada en Snowflake (100% Rust)" }</span></div>
                <div class="card-body" style="display: flex; flex-direction: column; gap: 8px; font-size: 13px;">
                    <div><strong>{ "Backend: " }</strong>{ "Rust (Axum + Tokio + SQLite) en http://127.0.0.1:8000" }</div>
                    <div><strong>{ "Frontend: " }</strong>{ "Rust (Yew + WebAssembly + Trunk + SVG) en http://127.0.0.1:5173" }</div>
                    <div><strong>{ "Rol RBAC activo: " }</strong><span class="mono">{ &props.active_role }</span></div>
                    <div><strong>{ "Pilares activos: " }</strong>{ "Ingestion + Copy History, Medallion Pipelines + Lineage, Time Travel + Clone, Query Profile, Semantic Views + Agent Studio + MCP, ML Scoring, Horizon Governance y Automations." }</div>
                </div>
            </div>
        </div>
    }
}
