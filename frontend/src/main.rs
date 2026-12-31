mod api;
mod charts;
mod components;
mod models;
mod pages;

use gloo_storage::{LocalStorage, Storage};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::components::sidebar::Sidebar;
use crate::components::topbar::Topbar;
use crate::models::{DatabaseTreeResponse, NavSection, WorkTab};
use crate::pages::activity::ActivityPage;
use crate::pages::ai_ml::{AgentStudioPage, McpToolsPage, MlModelsPage, SemanticViewsPage};
use crate::pages::dashboards::DashboardsPage;
use crate::pages::databases::{DatabasesPage, TableExplorerPage};
use crate::pages::diagram::DiagramPage;
use crate::pages::governance::{
    AutomationsPage, CatalogPage, GovernancePage, SavedQueriesPage, SearchPage, SettingsPage,
};
use crate::pages::history::HistoryPage;
use crate::pages::home::HomePage;
use crate::pages::pipelines::PipelinesPage;
use crate::pages::sql_editor::SqlEditorPage;
use crate::pages::upload::UploadPage;
use crate::pages::login::LoginPage;

const KEY_THEME: &str = "teinor_rust_dark_mode";
const KEY_ROLE: &str = "teinor_rust_active_role";
const KEY_USER: &str = "teinor_rust_logged_user";

#[derive(Properties, PartialEq)]
struct WorkspaceProps {
    user: crate::models::LoginResponse,
    on_logout: Callback<()>,
}

#[function_component(WorkspaceApp)]
fn workspace_app(props: &WorkspaceProps) -> Html {
    let active_section = use_state(|| NavSection::Home);
    let work_tabs = use_state(Vec::<WorkTab>::new);
    let active_work_tab_id = use_state(|| None::<String>);
    let sql_counter = use_state(|| 1u32);

    let sidebar_collapsed = use_state(|| false);
    let focus_mode = use_state(|| false);
    let dark_mode = use_state(|| LocalStorage::get::<bool>(KEY_THEME).unwrap_or(false));
    let active_role = use_state(|| props.user.role.clone());

    let db_tree = use_state(|| None::<DatabaseTreeResponse>);
    let db_loading = use_state(|| false);
    let toast = use_state(|| None::<String>);

    {
        let dark = *dark_mode;
        use_effect_with(dark, move |is_dark| {
            let _ = LocalStorage::set(KEY_THEME, *is_dark);
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Some(el) = doc.document_element() {
                    let classes = el.class_list();
                    if *is_dark {
                        let _ = classes.add_1("dark");
                    } else {
                        let _ = classes.remove_1("dark");
                    }
                }
            }
            || ()
        });
    }

    {
        let role = (*active_role).clone();
        use_effect_with(role, move |r| {
            let _ = LocalStorage::set(KEY_ROLE, r);
            || ()
        });
    }

    let refresh_db = {
        let db_tree = db_tree.clone();
        let db_loading = db_loading.clone();
        Callback::from(move |_| {
            let db_tree = db_tree.clone();
            let db_loading = db_loading.clone();
            spawn_local(async move {
                db_loading.set(true);
                if let Ok(tree) = api::get_database_tree().await {
                    db_tree.set(Some(tree));
                }
                db_loading.set(false);
            });
        })
    };

    {
        let refresh_db = refresh_db.clone();
        use_effect_with((), move |_| {
            refresh_db.emit(());
            || ()
        });
    }

    let show_toast = {
        let toast = toast.clone();
        Callback::from(move |msg: String| {
            toast.set(Some(msg));
        })
    };

    let open_sql_tab = {
        let work_tabs = work_tabs.clone();
        let active_work_tab_id = active_work_tab_id.clone();
        let sql_counter = sql_counter.clone();
        let db_tree = db_tree.clone();
        Callback::from(move |(initial_sql, custom_title): (String, String)| {
            let num = *sql_counter;
            sql_counter.set(num + 1);
            let id = format!("sql-{}-{}", js_sys::Date::now() as u64, num);
            let title = if custom_title.is_empty() {
                format!("Consulta_{num}.sql")
            } else {
                custom_title
            };
            // Inferir esquema si el SQL apunta a una tabla conocida de silver o gold
            let lower_sql = initial_sql.to_lowercase();
            let inferred_schema = db_tree
                .as_ref()
                .and_then(|tree| {
                    for sc in ["gold", "silver", "bronze"] {
                        for tbl in tree.tables_for(sc) {
                            if lower_sql.contains(&tbl.to_lowercase()) {
                                return Some(sc.to_string());
                            }
                        }
                    }
                    None
                })
                .unwrap_or_else(|| "bronze".to_string());
            let mut next = (*work_tabs).clone();
            next.push(WorkTab::Sql {
                id: id.clone(),
                title,
                sql: initial_sql,
                schema_context: inferred_schema,
            });
            work_tabs.set(next);
            active_work_tab_id.set(Some(id));
        })
    };

    let open_new_sql_default = {
        let open_sql_tab = open_sql_tab.clone();
        Callback::from(move |_| {
            open_sql_tab.emit(("SELECT * FROM ventas LIMIT 20;\n".to_string(), String::new()));
        })
    };

    let open_table_tab = {
        let work_tabs = work_tabs.clone();
        let active_work_tab_id = active_work_tab_id.clone();
        Callback::from(move |(schema, table): (String, String)| {
            let id = format!("tbl-{schema}-{table}");
            let mut next = (*work_tabs).clone();
            if !next.iter().any(|t| t.id() == id) {
                next.push(WorkTab::Table {
                    id: id.clone(),
                    title: table.clone(),
                    schema,
                    table,
                });
                work_tabs.set(next);
            }
            active_work_tab_id.set(Some(id));
        })
    };

    let close_work_tab = {
        let work_tabs = work_tabs.clone();
        let active_work_tab_id = active_work_tab_id.clone();
        Callback::from(move |id: String| {
            let next: Vec<WorkTab> = (*work_tabs)
                .iter()
                .filter(|t| t.id() != id)
                .cloned()
                .collect();
            if active_work_tab_id.as_deref() == Some(id.as_str()) {
                let fallback = next.last().map(|t| t.id().to_string());
                active_work_tab_id.set(fallback);
            }
            work_tabs.set(next);
        })
    };

    let on_navigate = {
        let active_section = active_section.clone();
        let work_tabs = work_tabs.clone();
        let active_work_tab_id = active_work_tab_id.clone();
        let open_new_sql_default = open_new_sql_default.clone();
        Callback::from(move |sec: NavSection| {
            if sec == NavSection::Worksheets {
                if let Some(existing) = work_tabs.iter().find(|t| matches!(t, WorkTab::Sql { .. })) {
                    active_work_tab_id.set(Some(existing.id().to_string()));
                } else {
                    open_new_sql_default.emit(());
                }
                return;
            }
            active_work_tab_id.set(None);
            active_section.set(sec);
        })
    };

    let on_save_query = {
        let show_toast = show_toast.clone();
        Callback::from(move |(sql, title): (String, String)| {
            let show_toast = show_toast.clone();
            spawn_local(async move {
                match api::create_saved_query(&title, "Worksheets", "Guardada desde SQL Editor.", &sql).await {
                    Ok(item) => show_toast.emit(format!("Guardada en SQLite: {}", item.name)),
                    Err(e) => show_toast.emit(format!("Error guardando consulta: {e}")),
                }
            });
        })
    };

    let on_change_role = {
        let active_role = active_role.clone();
        let show_toast = show_toast.clone();
        Callback::from(move |next_role: String| {
            active_role.set(next_role.clone());
            show_toast.emit(format!("Rol RBAC activo: {next_role}"));
        })
    };

    let active_work_tab = active_work_tab_id
        .as_deref()
        .and_then(|id| work_tabs.iter().find(|t| t.id() == id))
        .cloned();

    let active_nav = match &active_work_tab {
        Some(WorkTab::Sql { .. }) => NavSection::Worksheets,
        Some(WorkTab::Table { .. }) => NavSection::Databases,
        None => *active_section,
    };

    let toggle_theme = {
        let dark_mode = dark_mode.clone();
        Callback::from(move |_| dark_mode.set(!*dark_mode))
    };

    html! {
        <div class="app-shell">
            { if !*focus_mode {
                html! {
                    <Sidebar
                        active_nav={active_nav}
                        active_role={(*active_role).clone()}
                        user_name={props.user.name.clone()}
                        collapsed={*sidebar_collapsed}
                        dark_mode={*dark_mode}
                        db_tree={(*db_tree).clone()}
                        db_loading={*db_loading}
                        on_change_role={on_change_role.clone()}
                        on_toggle_collapse={{
                            let sidebar_collapsed = sidebar_collapsed.clone();
                            Callback::from(move |_| sidebar_collapsed.set(!*sidebar_collapsed))
                        }}
                        on_toggle_theme={toggle_theme.clone()}
                        on_refresh_db={refresh_db.clone()}
                        on_navigate={on_navigate.clone()}
                        on_new_sql={open_new_sql_default.clone()}
                        on_open_table={open_table_tab.clone()}
                        on_logout={props.on_logout.clone()}
                    />
                }
            } else { html! {} } }

            <main class="main-area">
                <Topbar
                    workspace_mode={active_work_tab.is_some()}
                    active_section={*active_section}
                    work_tabs={(*work_tabs).clone()}
                    active_work_tab_id={(*active_work_tab_id).clone()}
                    focus_mode={*focus_mode}
                    on_select_tab={{
                        let active_work_tab_id = active_work_tab_id.clone();
                        Callback::from(move |id: String| active_work_tab_id.set(Some(id)))
                    }}
                    on_close_tab={close_work_tab}
                    on_open_workspace={{
                        let work_tabs = work_tabs.clone();
                        let active_work_tab_id = active_work_tab_id.clone();
                        Callback::from(move |_| {
                            if let Some(last) = work_tabs.last() {
                                active_work_tab_id.set(Some(last.id().to_string()));
                            }
                        })
                    }}
                    on_new_sql={open_new_sql_default.clone()}
                    on_toggle_focus={{
                        let focus_mode = focus_mode.clone();
                        Callback::from(move |_| focus_mode.set(!*focus_mode))
                    }}
                />

                <div class="page-scroll">
                    { match active_work_tab {
                        Some(WorkTab::Sql { id, title, sql, schema_context }) => {
                            let work_tabs_c = work_tabs.clone();
                            let id_c = id.clone();
                            let on_change = Callback::from(move |next_sql: String| {
                                let updated: Vec<WorkTab> = (*work_tabs_c)
                                    .iter()
                                    .map(|t| match t {
                                        WorkTab::Sql { id: tid, title: tt, schema_context: sc, .. } if *tid == id_c => WorkTab::Sql {
                                            id: tid.clone(),
                                            title: tt.clone(),
                                            sql: next_sql.clone(),
                                            schema_context: sc.clone(),
                                        },
                                        other => other.clone(),
                                    })
                                    .collect();
                                work_tabs_c.set(updated);
                            });
                            let work_tabs_s = work_tabs.clone();
                            let id_s = id.clone();
                            let on_change_schema = Callback::from(move |next_schema: String| {
                                let updated: Vec<WorkTab> = (*work_tabs_s)
                                    .iter()
                                    .map(|t| match t {
                                        WorkTab::Sql { id: tid, title: tt, sql: sq, .. } if *tid == id_s => WorkTab::Sql {
                                            id: tid.clone(),
                                            title: tt.clone(),
                                            sql: sq.clone(),
                                            schema_context: next_schema.clone(),
                                        },
                                        other => other.clone(),
                                    })
                                    .collect();
                                work_tabs_s.set(updated);
                            });
                            html! {
                                <SqlEditorPage
                                    key={id}
                                    title={title}
                                    sql={sql}
                                    schema_context={schema_context}
                                    active_role={(*active_role).clone()}
                                    db_tree={(*db_tree).clone()}
                                    on_change_sql={on_change}
                                    on_change_schema={on_change_schema}
                                    on_save_query={on_save_query.clone()}
                                    on_refresh_db={refresh_db.clone()}
                                    on_open_diagram={on_navigate.reform(|_| NavSection::Diagram)}
                                />
                            }
                        }
                        Some(WorkTab::Table { id, schema, table, .. }) => html! {
                            <TableExplorerPage
                                key={id}
                                schema={schema}
                                table={table}
                                active_role={(*active_role).clone()}
                                on_open_sql={open_sql_tab.clone()}
                                on_refresh_db={refresh_db.clone()}
                                on_notify={show_toast.clone()}
                            />
                        },
                        None => match *active_section {
                            NavSection::Home => html! {
                                <HomePage
                                    db_tree={(*db_tree).clone()}
                                    on_navigate={on_navigate.clone()}
                                    on_new_sql={open_new_sql_default.clone()}
                                    on_reuse_sql={open_sql_tab.clone()}
                                />
                            },
                            NavSection::Upload => html! {
                                <UploadPage
                                    active_role={(*active_role).clone()}
                                    on_upload_success={{
                                        let refresh_db = refresh_db.clone();
                                        let open_table_tab = open_table_tab.clone();
                                        let show_toast = show_toast.clone();
                                        Callback::from(move |(schema, table): (String, String)| {
                                            refresh_db.emit(());
                                            show_toast.emit(format!("CSV cargado en {schema}.{table}"));
                                            open_table_tab.emit((schema, table));
                                        })
                                    }}
                                />
                            },
                            NavSection::Databases => html! {
                                <DatabasesPage
                                    db_tree={(*db_tree).clone()}
                                    filter_schema={None::<String>}
                                    active_role={(*active_role).clone()}
                                    on_refresh={refresh_db.clone()}
                                    on_open_table={open_table_tab.clone()}
                                    on_open_sql={open_sql_tab.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::Bronze => html! {
                                <DatabasesPage
                                    db_tree={(*db_tree).clone()}
                                    filter_schema={Some("bronze".to_string())}
                                    active_role={(*active_role).clone()}
                                    on_refresh={refresh_db.clone()}
                                    on_open_table={open_table_tab.clone()}
                                    on_open_sql={open_sql_tab.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::Silver => html! {
                                <DatabasesPage
                                    db_tree={(*db_tree).clone()}
                                    filter_schema={Some("silver".to_string())}
                                    active_role={(*active_role).clone()}
                                    on_refresh={refresh_db.clone()}
                                    on_open_table={open_table_tab.clone()}
                                    on_open_sql={open_sql_tab.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::Gold => html! {
                                <DatabasesPage
                                    db_tree={(*db_tree).clone()}
                                    filter_schema={Some("gold".to_string())}
                                    active_role={(*active_role).clone()}
                                    on_refresh={refresh_db.clone()}
                                    on_open_table={open_table_tab.clone()}
                                    on_open_sql={open_sql_tab.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::Pipelines => html! {
                                <PipelinesPage
                                    active_role={(*active_role).clone()}
                                    on_refresh_db={refresh_db.clone()}
                                    on_open_table={open_table_tab.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::Dashboards => html! {
                                <DashboardsPage db_tree={(*db_tree).clone()} />
                            },
                            NavSection::Diagram => html! {
                                <DiagramPage
                                    db_tree={(*db_tree).clone()}
                                    active_role={(*active_role).clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::History => html! {
                                <HistoryPage on_reuse_sql={open_sql_tab.clone()} />
                            },
                            NavSection::Activity => html! { <ActivityPage /> },
                            NavSection::SavedQueries => html! {
                                <SavedQueriesPage
                                    on_open_sql={open_sql_tab.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::AgentStudio => html! {
                                <AgentStudioPage
                                    active_role={(*active_role).clone()}
                                    on_open_sql={open_sql_tab.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::SemanticViews => html! {
                                <SemanticViewsPage
                                    active_role={(*active_role).clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::McpTools => html! {
                                <McpToolsPage />
                            },
                            NavSection::MlModels => html! {
                                <MlModelsPage
                                    active_role={(*active_role).clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::Catalog => html! {
                                <CatalogPage
                                    active_role={(*active_role).clone()}
                                    on_open_table={open_table_tab.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            NavSection::Governance => html! {
                                <GovernancePage
                                    active_role={(*active_role).clone()}
                                    on_change_role={on_change_role.clone()}
                                />
                            },
                            NavSection::Automations => html! {
                                <AutomationsPage on_notify={show_toast.clone()} />
                            },
                            NavSection::Search => html! {
                                <SearchPage
                                    db_tree={(*db_tree).clone()}
                                    on_open_table={open_table_tab.clone()}
                                    on_open_sql={open_sql_tab.clone()}
                                    on_navigate={on_navigate.clone()}
                                />
                            },
                            NavSection::Settings | NavSection::Worksheets => html! {
                                <SettingsPage
                                    dark_mode={*dark_mode}
                                    active_role={(*active_role).clone()}
                                    on_toggle_theme={toggle_theme.clone()}
                                />
                            },
                        },
                    } }
                </div>
            </main>

            { if let Some(msg) = (*toast).as_ref() {
                let toast_c = toast.clone();
                html! {
                    <div class="toast" onclick={Callback::from(move |_| toast_c.set(None))}>
                        { msg }
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}

#[function_component(App)]
fn app() -> Html {
    let user = use_state(|| LocalStorage::get::<crate::models::LoginResponse>(KEY_USER).ok());
    if let Some(current_user) = (*user).clone() {
        let user_state_for_logout = user.clone();
        let on_logout = Callback::from(move |_| {
            let _ = LocalStorage::delete(KEY_USER);
            let _ = LocalStorage::delete(KEY_ROLE);
            user_state_for_logout.set(None);
        });
        html! { <WorkspaceApp user={current_user} on_logout={on_logout} /> }
    } else {
        let user_state = user.clone();
        html! {
            <LoginPage on_login={Callback::from(move |logged_user: crate::models::LoginResponse| {
                let _ = LocalStorage::set(KEY_USER, logged_user.clone());
                let _ = LocalStorage::set(KEY_ROLE, logged_user.role.clone());
                user_state.set(Some(logged_user));
            })} />
        }
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
<<<<<<< HEAD
...
=======
...
>>>>>>> origin/autenticacion
