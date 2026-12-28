mod api;
mod charts;
mod components;
mod models;
mod pages;

use gloo_storage::{LocalStorage, Storage};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::components::icons::icon_check;
use crate::components::sidebar::Sidebar;
use crate::components::topbar::Topbar;
use crate::models::{
    DatabaseTreeResponse, HealthResponse, NavSection, WorkspaceFileLink, WorkspaceFileRecord,
    WorkspaceRecord, WorksheetTab,
};
use crate::pages::dashboards::DashboardsPage;
use crate::pages::databases::DatabasesPage;
use crate::pages::history::HistoryPage;
use crate::pages::home::HomePage;
use crate::pages::sql_editor::SqlEditorPage;
use crate::pages::upload::UploadPage;
use crate::pages::workspaces::WorkspacesPage;

const KEY_DARK_MODE: &str = "teinor_dark_mode";
const KEY_WORKSHEETS: &str = "teinor_worksheets";

const DEFAULT_SQL: &str = "-- Selecciona una tabla del panel izquierdo o ejecuta una consulta de solo lectura\nSELECT name AS tabla\nFROM sqlite_master\nWHERE type = 'table'\nORDER BY name;";

fn default_worksheet(num: u32) -> WorksheetTab {
    WorksheetTab {
        id: format!("ws-{}-{num}", js_sys::Date::now() as u64),
        title: format!("Worksheet {num}"),
        sql: DEFAULT_SQL.to_string(),
        workspace_link: None,
    }
}

fn load_initial_worksheets() -> Vec<WorksheetTab> {
    if let Ok(saved) = LocalStorage::get::<Vec<WorksheetTab>>(KEY_WORKSHEETS) {
        if !saved.is_empty() {
            return saved;
        }
    }
    vec![default_worksheet(1)]
}

#[function_component(App)]
fn app() -> Html {
    let active_nav = use_state(|| NavSection::Home);
    let sidebar_collapsed = use_state(|| false);
    // Light mode default (Snowsight-inspired)
    let dark_mode = use_state(|| LocalStorage::get::<bool>(KEY_DARK_MODE).unwrap_or(false));

    let worksheets = use_state(load_initial_worksheets);
    let active_worksheet_id = use_state(|| {
        worksheets
            .first()
            .map(|w| w.id.clone())
            .unwrap_or_default()
    });
    let ws_counter = use_state(|| (worksheets.len() as u32) + 1);

    let selected_db_table = use_state(|| None::<(String, String)>);
    let selected_dashboard_table = use_state(|| None::<String>);

    let health = use_state(|| None::<HealthResponse>);
    let db_tree = use_state(|| None::<DatabaseTreeResponse>);
    let db_loading = use_state(|| false);
    let toast = use_state(|| None::<String>);

    // Sync dark mode class on <html>
    {
        let dark = *dark_mode;
        use_effect_with(dark, move |is_dark| {
            let _ = LocalStorage::set(KEY_DARK_MODE, *is_dark);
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

    // Persist worksheets in LocalStorage
    {
        let ws = (*worksheets).clone();
        use_effect_with(ws, move |list| {
            let _ = LocalStorage::set(KEY_WORKSHEETS, list);
            || ()
        });
    }

    let refresh_all = {
        let health = health.clone();
        let db_tree = db_tree.clone();
        let db_loading = db_loading.clone();
        Callback::from(move |_| {
            let health = health.clone();
            let db_tree = db_tree.clone();
            let db_loading = db_loading.clone();
            spawn_local(async move {
                db_loading.set(true);
                match api::get_health().await {
                    Ok(h) => health.set(Some(h)),
                    Err(_) => health.set(None),
                }
                if let Ok(tree) = api::get_database_tree().await {
                    db_tree.set(Some(tree));
                }
                db_loading.set(false);
            });
        })
    };

    {
        let refresh_all = refresh_all.clone();
        use_effect_with((), move |_| {
            refresh_all.emit(());
            || ()
        });
    }

    let show_toast = {
        let toast = toast.clone();
        Callback::from(move |msg: String| {
            toast.set(Some(msg));
        })
    };

    let open_sql_in_worksheet = {
        let worksheets = worksheets.clone();
        let active_worksheet_id = active_worksheet_id.clone();
        let ws_counter = ws_counter.clone();
        let active_nav = active_nav.clone();
        Callback::from(move |(sql, title): (String, String)| {
            let num = *ws_counter;
            ws_counter.set(num + 1);
            let id = format!("ws-{}-{num}", js_sys::Date::now() as u64);
            let tab_title = if title.trim().is_empty() {
                format!("Worksheet {num}")
            } else {
                title.trim().to_string()
            };
            let mut next = (*worksheets).clone();
            next.push(WorksheetTab {
                id: id.clone(),
                title: tab_title,
                sql,
                workspace_link: None,
            });
            worksheets.set(next);
            active_worksheet_id.set(id);
            active_nav.set(NavSection::Worksheets);
        })
    };

    let open_workspace_file = {
        let worksheets = worksheets.clone();
        let active_worksheet_id = active_worksheet_id.clone();
        let ws_counter = ws_counter.clone();
        let active_nav = active_nav.clone();
        Callback::from(move |(ws, file): (WorkspaceRecord, WorkspaceFileRecord)| {
            let link = WorkspaceFileLink {
                workspace_id: ws.id,
                workspace_name: ws.name.clone(),
                folder_id: file.folder_id,
                file_id: file.id,
                file_name: file.name.clone(),
                created_at: file.created_at.clone(),
                updated_at: file.updated_at.clone(),
            };
            let existing_id = worksheets.iter().find_map(|w| {
                w.workspace_link
                    .as_ref()
                    .filter(|l| l.workspace_id == ws.id && l.file_id == file.id)
                    .map(|_| w.id.clone())
            });
            if let Some(id) = existing_id {
                let next: Vec<WorksheetTab> = (*worksheets)
                    .iter()
                    .map(|w| {
                        if w.id == id {
                            WorksheetTab {
                                id: w.id.clone(),
                                title: file.name.clone(),
                                sql: file.content.clone(),
                                workspace_link: Some(link.clone()),
                            }
                        } else {
                            w.clone()
                        }
                    })
                    .collect();
                worksheets.set(next);
                active_worksheet_id.set(id);
                active_nav.set(NavSection::Worksheets);
                return;
            }
            let num = *ws_counter;
            ws_counter.set(num + 1);
            let id = format!("ws-{}-{num}", js_sys::Date::now() as u64);
            let mut next = (*worksheets).clone();
            next.push(WorksheetTab {
                id: id.clone(),
                title: file.name,
                sql: file.content,
                workspace_link: Some(link),
            });
            worksheets.set(next);
            active_worksheet_id.set(id);
            active_nav.set(NavSection::Worksheets);
        })
    };

    let link_worksheet_to_file = {
        let worksheets = worksheets.clone();
        Callback::from(move |(tab_id, link): (String, WorkspaceFileLink)| {
            let next: Vec<WorksheetTab> = (*worksheets)
                .iter()
                .map(|w| {
                    if w.id == tab_id {
                        WorksheetTab {
                            id: w.id.clone(),
                            title: link.file_name.clone(),
                            sql: w.sql.clone(),
                            workspace_link: Some(link.clone()),
                        }
                    } else {
                        w.clone()
                    }
                })
                .collect();
            worksheets.set(next);
        })
    };

    let new_worksheet = {
        let open_sql_in_worksheet = open_sql_in_worksheet.clone();
        let db_tree = db_tree.clone();
        Callback::from(move |_| {
            let initial_sql = db_tree
                .as_ref()
                .and_then(|t| t.all_qualified().into_iter().next())
                .map(|(_, tbl)| format!("SELECT *\nFROM \"{tbl}\"\nLIMIT 100;"))
                .unwrap_or_else(|| DEFAULT_SQL.to_string());
            open_sql_in_worksheet.emit((initial_sql, String::new()));
        })
    };

    let close_worksheet = {
        let worksheets = worksheets.clone();
        let active_worksheet_id = active_worksheet_id.clone();
        Callback::from(move |id: String| {
            if worksheets.len() <= 1 {
                return;
            }
            let next: Vec<WorksheetTab> = (*worksheets)
                .iter()
                .filter(|w| w.id != id)
                .cloned()
                .collect();
            if *active_worksheet_id == id {
                if let Some(last) = next.last() {
                    active_worksheet_id.set(last.id.clone());
                }
            }
            worksheets.set(next);
        })
    };

    let rename_worksheet = {
        let worksheets = worksheets.clone();
        Callback::from(move |(id, new_title): (String, String)| {
            let next: Vec<WorksheetTab> = (*worksheets)
                .iter()
                .map(|w| {
                    if w.id == id {
                        WorksheetTab {
                            id: w.id.clone(),
                            title: new_title.clone(),
                            sql: w.sql.clone(),
                            workspace_link: w.workspace_link.clone(),
                        }
                    } else {
                        w.clone()
                    }
                })
                .collect();
            worksheets.set(next);
        })
    };

    let update_active_sql = {
        let worksheets = worksheets.clone();
        let active_id = (*active_worksheet_id).clone();
        Callback::from(move |next_sql: String| {
            let next: Vec<WorksheetTab> = (*worksheets)
                .iter()
                .map(|w| {
                    if w.id == active_id {
                        WorksheetTab {
                            id: w.id.clone(),
                            title: w.title.clone(),
                            sql: next_sql.clone(),
                            workspace_link: w.workspace_link.clone(),
                        }
                    } else {
                        w.clone()
                    }
                })
                .collect();
            worksheets.set(next);
        })
    };

    let open_table_in_databases = {
        let selected_db_table = selected_db_table.clone();
        let active_nav = active_nav.clone();
        Callback::from(move |(schema, table): (String, String)| {
            selected_db_table.set(Some((schema, table)));
            active_nav.set(NavSection::Databases);
        })
    };

    let open_table_in_dashboard = {
        let selected_dashboard_table = selected_dashboard_table.clone();
        let active_nav = active_nav.clone();
        Callback::from(move |table: String| {
            selected_dashboard_table.set(Some(table));
            active_nav.set(NavSection::Dashboards);
        })
    };

    let on_navigate = {
        let active_nav = active_nav.clone();
        Callback::from(move |sec: NavSection| {
            active_nav.set(sec);
        })
    };

    let active_worksheet = worksheets
        .iter()
        .find(|w| w.id == *active_worksheet_id)
        .or_else(|| worksheets.first())
        .cloned()
        .unwrap_or_else(|| default_worksheet(1));

    html! {
        <div class="app-shell">
            <Sidebar
                active_nav={*active_nav}
                collapsed={*sidebar_collapsed}
                dark_mode={*dark_mode}
                health={(*health).clone()}
                db_tree={(*db_tree).clone()}
                db_loading={*db_loading}
                on_toggle_collapse={{
                    let sidebar_collapsed = sidebar_collapsed.clone();
                    Callback::from(move |_| sidebar_collapsed.set(!*sidebar_collapsed))
                }}
                on_toggle_theme={{
                    let dark_mode = dark_mode.clone();
                    Callback::from(move |_| dark_mode.set(!*dark_mode))
                }}
                on_refresh_all={refresh_all.clone()}
                on_navigate={on_navigate.clone()}
                on_new_worksheet={new_worksheet.clone()}
            />

            <main class="main-area">
                <Topbar
                    active_nav={*active_nav}
                    worksheets={(*worksheets).clone()}
                    active_worksheet_id={active_worksheet.id.clone()}
                    on_select_worksheet={{
                        let active_worksheet_id = active_worksheet_id.clone();
                        Callback::from(move |id: String| active_worksheet_id.set(id))
                    }}
                    on_close_worksheet={close_worksheet}
                    on_rename_worksheet={rename_worksheet}
                    on_new_worksheet={new_worksheet.clone()}
                    on_refresh_all={refresh_all.clone()}
                    db_loading={*db_loading}
                />

                <div class="page-body">
                    { match *active_nav {
                        NavSection::Home => html! {
                            <HomePage
                                health={(*health).clone()}
                                db_tree={(*db_tree).clone()}
                                on_navigate={on_navigate.clone()}
                                on_new_worksheet={new_worksheet.clone()}
                                on_open_sql={open_sql_in_worksheet.clone()}
                                on_open_table={open_table_in_databases.clone()}
                                on_refresh_all={refresh_all.clone()}
                            />
                        },
                        NavSection::Workspaces => html! {
                            <WorkspacesPage
                                db_tree={(*db_tree).clone()}
                                on_open_workspace_file={open_workspace_file.clone()}
                                on_notify={show_toast.clone()}
                            />
                        },
                        NavSection::Worksheets => html! {
                            <SqlEditorPage
                                key={active_worksheet.id.clone()}
                                worksheet={active_worksheet.clone()}
                                db_tree={(*db_tree).clone()}
                                on_change_sql={update_active_sql}
                                on_open_table={open_table_in_databases.clone()}
                                on_open_workspace_file={open_workspace_file.clone()}
                                on_link_worksheet_to_file={link_worksheet_to_file.clone()}
                                on_navigate_workspaces={on_navigate.reform(|_| NavSection::Workspaces)}
                                on_refresh_db={refresh_all.clone()}
                                on_notify={show_toast.clone()}
                            />
                        },
                        NavSection::Dashboards => html! {
                            <DashboardsPage
                                db_tree={(*db_tree).clone()}
                                initial_table={(*selected_dashboard_table).clone()}
                                on_open_sql={open_sql_in_worksheet.clone()}
                                on_navigate_upload={on_navigate.reform(|_| NavSection::Upload)}
                            />
                        },
                        NavSection::Databases => html! {
                            <DatabasesPage
                                db_tree={(*db_tree).clone()}
                                selected_table={(*selected_db_table).clone()}
                                on_select_table={{
                                    let selected_db_table = selected_db_table.clone();
                                    Callback::from(move |sel| selected_db_table.set(sel))
                                }}
                                on_refresh={refresh_all.clone()}
                                on_open_sql={open_sql_in_worksheet.clone()}
                                on_open_dashboard={open_table_in_dashboard.clone()}
                                on_navigate_upload={on_navigate.reform(|_| NavSection::Upload)}
                                on_notify={show_toast.clone()}
                            />
                        },
                        NavSection::Upload => html! {
                            <UploadPage
                                db_tree={(*db_tree).clone()}
                                on_upload_success={{
                                    let refresh_all = refresh_all.clone();
                                    let show_toast = show_toast.clone();
                                    Callback::from(move |(schema, table): (String, String)| {
                                        refresh_all.emit(());
                                        show_toast.emit(format!("Tabla {schema}.{table} cargada correctamente."));
                                    })
                                }}
                                on_open_table={open_table_in_databases.clone()}
                                on_open_sql={open_sql_in_worksheet.clone()}
                                on_open_dashboard={open_table_in_dashboard.clone()}
                            />
                        },
                        NavSection::History => html! {
                            <HistoryPage
                                on_open_sql={open_sql_in_worksheet.clone()}
                                on_notify={show_toast.clone()}
                            />
                        },
                    } }
                </div>
            </main>

            { if let Some(msg) = (*toast).as_ref() {
                let toast_c = toast.clone();
                html! {
                    <div class="toast" onclick={Callback::from(move |_| toast_c.set(None))} title="Click para cerrar">
                        <span style="color: #34d399; display: flex;">{ icon_check(14) }</span>
                        <span>{ msg }</span>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
