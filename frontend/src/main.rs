mod api;
mod charts;
mod components;
mod models;
mod pages;

use gloo_storage::{LocalStorage, Storage};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::components::icons::{icon_check, icon_close};
use crate::components::sidebar::Sidebar;
use crate::components::topbar::Topbar;
use crate::models::{
    AppTab, DatabaseTreeResponse, ExplorerTab, HealthResponse, NavSection, WorkspaceFileLink,
    WorkspaceFileRecord, WorkspaceRecord, WorksheetTab,
};
use crate::pages::dashboards::DashboardsPage;
use crate::pages::databases::DatabasesPage;
use crate::pages::history::HistoryPage;
use crate::pages::home::HomePage;
use crate::pages::pipelines::PipelinesPage;
use crate::pages::saved_queries::SavedQueriesPage;
use crate::pages::sql_editor::SqlEditorPage;
use crate::pages::templates::TemplatesPage;
use crate::pages::upload::UploadPage;
use crate::pages::workspaces::WorkspacesPage;

const KEY_DARK_MODE: &str = "teinor_dark_mode";
const KEY_WORKSHEETS: &str = "teinor_worksheets";

const DEFAULT_SQL: &str = "-- Selecciona una tabla del panel izquierdo o ejecuta una consulta de solo lectura\nSELECT name AS tabla\nFROM sqlite_master\nWHERE type = 'table'\nORDER BY name;";

fn default_worksheet(num: u32) -> WorksheetTab {
    WorksheetTab {
        id: format!("ws-{}-{num}", js_sys::Date::now() as u64),
        title: format!("Worksheet {num}.sql"),
        sql: DEFAULT_SQL.to_string(),
        workspace_link: None,
    }
}

fn next_untitled_num(worksheets: &[WorksheetTab]) -> u32 {
    let mut used = std::collections::BTreeSet::new();
    for w in worksheets {
        let lower = w.title.trim().to_lowercase();
        let stem = lower.strip_suffix(".sql").unwrap_or(&lower);
        let num_part = stem
            .strip_prefix("untitled ")
            .or_else(|| stem.strip_prefix("worksheet "))
            .or_else(|| stem.strip_prefix("untitled"))
            .or_else(|| stem.strip_prefix("worksheet"));
        if let Some(rest) = num_part {
            if let Ok(n) = rest.trim().parse::<u32>() {
                if n >= 1 {
                    used.insert(n);
                }
            }
        }
    }
    let mut candidate = 1u32;
    while used.contains(&candidate) {
        candidate += 1;
    }
    candidate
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
    let banner_open = use_state(|| true);
    let panel_open = use_state(|| true);
    let explorer_tab = use_state(|| ExplorerTab::Workspaces);
    let explorer_search_open = use_state(|| false);
    let ws_refresh_tick = use_state(|| 0u32);
    let selected_ws_id = use_state(|| None::<i64>);

    // Light mode default (Snowsight-inspired)
    let dark_mode = use_state(|| LocalStorage::get::<bool>(KEY_DARK_MODE).unwrap_or(false));

    let worksheets = use_state(load_initial_worksheets);
    let active_worksheet_id = use_state(|| {
        worksheets
            .first()
            .map(|w| w.id.clone())
            .unwrap_or_default()
    });

    let open_tabs = use_state(|| {
        let mut tabs = vec![AppTab::Home];
        for w in worksheets.iter() {
            tabs.push(AppTab::Worksheet(w.id.clone()));
        }
        tabs
    });
    let active_tab = use_state(|| AppTab::Home);

    let selected_db_table = use_state(|| None::<(String, String)>);
    let selected_dashboard_table = use_state(|| None::<String>);

    let health = use_state(|| None::<HealthResponse>);
    let db_tree = use_state(|| None::<DatabaseTreeResponse>);
    let db_loading = use_state(|| false);
    let toast = use_state(|| None::<(u32, String)>);
    let toast_seq = use_mut_ref(|| 0u32);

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
        let ws_refresh_tick = ws_refresh_tick.clone();
        Callback::from(move |_| {
            let health = health.clone();
            let db_tree = db_tree.clone();
            let db_loading = db_loading.clone();
            ws_refresh_tick.set(*ws_refresh_tick + 1);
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

    let bump_ws_tick = {
        let ws_refresh_tick = ws_refresh_tick.clone();
        Callback::from(move |_| {
            ws_refresh_tick.set(ws_refresh_tick.wrapping_add(1));
        })
    };

    let show_toast = {
        let toast = toast.clone();
        let toast_seq = toast_seq.clone();
        Callback::from(move |msg: String| {
            let seq = {
                let mut g = toast_seq.borrow_mut();
                *g = g.wrapping_add(1);
                *g
            };
            toast.set(Some((seq, msg)));
            if let Some(win) = web_sys::window() {
                let toast_c = toast.clone();
                let seq_ref = toast_seq.clone();
                let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
                    if *seq_ref.borrow() == seq {
                        toast_c.set(None);
                    }
                });
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                    wasm_bindgen::JsCast::unchecked_ref(&cb),
                    3500,
                );
            }
        })
    };

    let open_tab = {
        let open_tabs = open_tabs.clone();
        let active_tab = active_tab.clone();
        let active_worksheet_id = active_worksheet_id.clone();
        let selected_db_table = selected_db_table.clone();
        Callback::from(move |tab: AppTab| {
            match &tab {
                AppTab::Worksheet(id) => active_worksheet_id.set(id.clone()),
                AppTab::Table(schema, table) => {
                    selected_db_table.set(Some((schema.clone(), table.clone())));
                }
                _ => {}
            }
            if !open_tabs.contains(&tab) {
                let mut next = (*open_tabs).clone();
                next.push(tab.clone());
                open_tabs.set(next);
            }
            active_tab.set(tab);
        })
    };

    let close_tab = {
        let open_tabs = open_tabs.clone();
        let active_tab = active_tab.clone();
        let worksheets = worksheets.clone();
        let active_worksheet_id = active_worksheet_id.clone();
        Callback::from(move |tab: AppTab| {
            if tab == AppTab::Home {
                return;
            }
            let next_tabs: Vec<AppTab> = (*open_tabs)
                .iter()
                .filter(|t| **t != tab)
                .cloned()
                .collect();
            let final_tabs = if next_tabs.is_empty() {
                vec![AppTab::Home]
            } else {
                next_tabs
            };
            if let AppTab::Worksheet(id) = &tab {
                let next_ws: Vec<WorksheetTab> = (*worksheets)
                    .iter()
                    .filter(|w| w.id != *id)
                    .cloned()
                    .collect();
                if *active_worksheet_id == *id {
                    active_worksheet_id.set(
                        next_ws
                            .last()
                            .map(|w| w.id.clone())
                            .unwrap_or_default(),
                    );
                }
                worksheets.set(next_ws);
            }
            if *active_tab == tab {
                let fallback = final_tabs.last().cloned().unwrap_or(AppTab::Home);
                if let AppTab::Worksheet(ref id) = fallback {
                    active_worksheet_id.set(id.clone());
                }
                active_tab.set(fallback);
            }
            open_tabs.set(final_tabs);
        })
    };

    let open_sql_in_worksheet = {
        let worksheets = worksheets.clone();
        let active_worksheet_id = active_worksheet_id.clone();
        let open_tabs = open_tabs.clone();
        let active_tab = active_tab.clone();
        Callback::from(move |(sql, title): (String, String)| {
            let num = next_untitled_num(&worksheets);
            let id = format!("ws-{}-{num}", js_sys::Date::now() as u64);
            let tab_title = if title.trim().is_empty() {
                format!("Untitled {num}.sql")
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
            active_worksheet_id.set(id.clone());
            let new_tab = AppTab::Worksheet(id);
            let mut tabs = (*open_tabs).clone();
            if !tabs.contains(&new_tab) {
                tabs.push(new_tab.clone());
            }
            open_tabs.set(tabs);
            active_tab.set(new_tab);
        })
    };

    let open_workspace_file = {
        let worksheets = worksheets.clone();
        let active_worksheet_id = active_worksheet_id.clone();
        let open_tabs = open_tabs.clone();
        let active_tab = active_tab.clone();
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
            let target_id = if let Some(id) = existing_id {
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
                id
            } else {
                let num = next_untitled_num(&worksheets);
                let id = format!("ws-{}-{num}", js_sys::Date::now() as u64);
                let mut next = (*worksheets).clone();
                next.push(WorksheetTab {
                    id: id.clone(),
                    title: file.name,
                    sql: file.content,
                    workspace_link: Some(link),
                });
                worksheets.set(next);
                id
            };
            active_worksheet_id.set(target_id.clone());
            let tab = AppTab::Worksheet(target_id);
            let mut tabs = (*open_tabs).clone();
            if !tabs.contains(&tab) {
                tabs.push(tab.clone());
            }
            open_tabs.set(tabs);
            active_tab.set(tab);
        })
    };

    let link_worksheet_to_file = {
        let worksheets = worksheets.clone();
        let ws_refresh_tick = ws_refresh_tick.clone();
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
            ws_refresh_tick.set(*ws_refresh_tick + 1);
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

    let active_nav = active_tab.nav_section();
    let active_worksheet = match &*active_tab {
        AppTab::Worksheet(id) => worksheets.iter().find(|w| w.id == *id).cloned(),
        _ => worksheets
            .iter()
            .find(|w| w.id == *active_worksheet_id)
            .cloned(),
    }
    .or_else(|| worksheets.first().cloned())
    .unwrap_or_else(|| default_worksheet(1));

    let update_active_sql = {
        let worksheets = worksheets.clone();
        let target_id = active_worksheet.id.clone();
        Callback::from(move |next_sql: String| {
            let next: Vec<WorksheetTab> = (*worksheets)
                .iter()
                .map(|w| {
                    if w.id == target_id {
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
        let open_tab = open_tab.clone();
        let panel_open = panel_open.clone();
        let explorer_tab = explorer_tab.clone();
        Callback::from(move |(schema, table): (String, String)| {
            explorer_tab.set(ExplorerTab::Databases);
            panel_open.set(true);
            open_tab.emit(AppTab::Table(schema, table));
        })
    };

    let open_table_in_dashboard = {
        let selected_dashboard_table = selected_dashboard_table.clone();
        let open_tab = open_tab.clone();
        Callback::from(move |table: String| {
            selected_dashboard_table.set(Some(table));
            open_tab.emit(AppTab::Dashboards);
        })
    };

    let on_navigate = {
        let open_tab = open_tab.clone();
        let worksheets = worksheets.clone();
        let new_worksheet = new_worksheet.clone();
        let active_worksheet_id = active_worksheet_id.clone();
        let panel_open = panel_open.clone();
        let explorer_tab = explorer_tab.clone();
        Callback::from(move |sec: NavSection| match sec {
            NavSection::Home => open_tab.emit(AppTab::Home),
            NavSection::Workspaces => open_tab.emit(AppTab::Workspaces),
            NavSection::Worksheets => {
                if let Some(id) = worksheets
                    .iter()
                    .find(|w| w.id == *active_worksheet_id)
                    .or_else(|| worksheets.first())
                    .map(|w| w.id.clone())
                {
                    open_tab.emit(AppTab::Worksheet(id));
                } else {
                    new_worksheet.emit(());
                }
            }
            NavSection::SavedQueries => open_tab.emit(AppTab::SavedQueries),
            NavSection::Templates => open_tab.emit(AppTab::Templates),
            NavSection::Pipelines => open_tab.emit(AppTab::Pipelines),
            NavSection::Dashboards => open_tab.emit(AppTab::Dashboards),
            NavSection::Databases => {
                explorer_tab.set(ExplorerTab::Databases);
                panel_open.set(true);
                open_tab.emit(AppTab::Databases);
            }
            NavSection::Upload => open_tab.emit(AppTab::Upload),
            NavSection::History => open_tab.emit(AppTab::History),
        })
    };

    let active_ws_link = match &*active_tab {
        AppTab::Worksheet(_) => active_worksheet
            .workspace_link
            .as_ref()
            .map(|l| (l.workspace_id, l.file_id)),
        _ => None,
    };

    let db_ok = health.as_ref().map(|h| h.db_connected).unwrap_or(false);
    let db_path = health
        .as_ref()
        .map(|h| h.db_path.as_str())
        .unwrap_or("teinor.db");

    html! {
        <div class="shell-root">
            { if *banner_open {
                let cls = if db_ok { "ban ok" } else { "ban warn" };
                html! {
                    <div id="ban" class={cls}>
                        <span class="row" style="gap: 8px;">
                            <span>
                                { if db_ok {
                                    format!("✓ Bienvenido a TEINOR DATA WORKSPACE. Conectado en vivo · FastAPI + SQLite ({db_path}).")
                                } else if *db_loading {
                                    "Conectando con TEINOR DATA WORKSPACE…".to_string()
                                } else {
                                    "⚠ Sin conexión con el servidor FastAPI. Verifica el servicio en Render.".to_string()
                                } }
                            </span>
                        </span>
                        <button
                            class="g icon-only"
                            aria-label="Cerrar aviso"
                            onclick={{
                                let banner_open = banner_open.clone();
                                Callback::from(move |_| banner_open.set(false))
                            }}
                        >
                            { icon_close(14) }
                        </button>
                    </div>
                }
            } else { html! {} } }

            <div id="app">
                <Sidebar
                    active_tab={(*active_tab).clone()}
                    active_nav={active_nav}
                    panel_open={*panel_open}
                    explorer_tab={*explorer_tab}
                    search_open={*explorer_search_open}
                    dark_mode={*dark_mode}
                    health={(*health).clone()}
                    db_tree={(*db_tree).clone()}
                    db_loading={*db_loading}
                    active_ws_link={active_ws_link}
                    ws_refresh_tick={*ws_refresh_tick}
                    selected_ws_id={*selected_ws_id}
                    on_select_ws={{
                        let selected_ws_id = selected_ws_id.clone();
                        Callback::from(move |id: Option<i64>| selected_ws_id.set(id))
                    }}
                    on_ws_data_changed={bump_ws_tick.clone()}
                    on_toggle_panel={{
                        let panel_open = panel_open.clone();
                        Callback::from(move |_| panel_open.set(!*panel_open))
                    }}
                    on_set_panel={{
                        let panel_open = panel_open.clone();
                        let explorer_tab = explorer_tab.clone();
                        Callback::from(move |(open, tab): (bool, ExplorerTab)| {
                            panel_open.set(open);
                            explorer_tab.set(tab);
                        })
                    }}
                    on_toggle_search={{
                        let explorer_search_open = explorer_search_open.clone();
                        Callback::from(move |_| explorer_search_open.set(!*explorer_search_open))
                    }}
                    on_toggle_theme={{
                        let dark_mode = dark_mode.clone();
                        Callback::from(move |_| dark_mode.set(!*dark_mode))
                    }}
                    on_refresh_all={refresh_all.clone()}
                    on_open_tab={open_tab.clone()}
                    on_new_worksheet={new_worksheet.clone()}
                    on_open_table={open_table_in_databases.clone()}
                    on_open_workspace_file={open_workspace_file.clone()}
                    on_notify={show_toast.clone()}
                />

                <main class="main">
                    <Topbar
                        open_tabs={(*open_tabs).clone()}
                        active_tab={(*active_tab).clone()}
                        worksheets={(*worksheets).clone()}
                        panel_open={*panel_open}
                        db_loading={*db_loading}
                        on_select_tab={open_tab.clone()}
                        on_close_tab={close_tab}
                        on_rename_worksheet={rename_worksheet}
                        on_new_worksheet={new_worksheet.clone()}
                        on_toggle_panel={{
                            let panel_open = panel_open.clone();
                            Callback::from(move |_| panel_open.set(!*panel_open))
                        }}
                        on_refresh_all={refresh_all.clone()}
                    />

                    <div id="body" class="page-body">
                        { match &*active_tab {
                            AppTab::Home => html! {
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
                            AppTab::Workspaces => html! {
                                <WorkspacesPage
                                    db_tree={(*db_tree).clone()}
                                    hide_sidebar={*panel_open}
                                    ws_refresh_tick={*ws_refresh_tick}
                                    selected_ws_id={*selected_ws_id}
                                    on_select_ws={{
                                        let selected_ws_id = selected_ws_id.clone();
                                        Callback::from(move |id: Option<i64>| selected_ws_id.set(id))
                                    }}
                                    on_open_workspace_file={open_workspace_file.clone()}
                                    on_data_changed={bump_ws_tick.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            AppTab::Worksheet(_) => html! {
                                <SqlEditorPage
                                    key={active_worksheet.id.clone()}
                                    worksheet={active_worksheet.clone()}
                                    db_tree={(*db_tree).clone()}
                                    ws_refresh_tick={*ws_refresh_tick}
                                    global_panel_open={*panel_open}
                                    on_close_global_panel={{
                                        let panel_open = panel_open.clone();
                                        Callback::from(move |_| panel_open.set(false))
                                    }}
                                    on_change_sql={update_active_sql}
                                    on_open_table={open_table_in_databases.clone()}
                                    on_open_workspace_file={open_workspace_file.clone()}
                                    on_link_worksheet_to_file={link_worksheet_to_file.clone()}
                                    on_navigate_workspaces={open_tab.reform(|_| AppTab::Workspaces)}
                                    on_refresh_db={refresh_all.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            AppTab::SavedQueries => html! {
                                <SavedQueriesPage
                                    on_open_sql={open_sql_in_worksheet.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                            AppTab::Templates => html! {
                                <TemplatesPage
                                    db_tree={(*db_tree).clone()}
                                    on_open_sql={open_sql_in_worksheet.clone()}
                                />
                            },
                            AppTab::Pipelines => html! {
                                <PipelinesPage
                                    db_tree={(*db_tree).clone()}
                                    on_open_table={open_table_in_databases.clone()}
                                    on_open_upload={open_tab.reform(|_| AppTab::Upload)}
                                />
                            },
                            AppTab::Dashboards => html! {
                                <DashboardsPage
                                    db_tree={(*db_tree).clone()}
                                    initial_table={(*selected_dashboard_table).clone()}
                                    on_open_sql={open_sql_in_worksheet.clone()}
                                    on_navigate_upload={open_tab.reform(|_| AppTab::Upload)}
                                />
                            },
                            AppTab::Databases | AppTab::Table(_, _) => {
                                let sel = match &*active_tab {
                                    AppTab::Table(s, t) => Some((s.clone(), t.clone())),
                                    _ => None,
                                };
                                html! {
                                    <DatabasesPage
                                        db_tree={(*db_tree).clone()}
                                        selected_table={sel}
                                        hide_sidebar={*panel_open}
                                        on_select_table={{
                                            let selected_db_table = selected_db_table.clone();
                                            let open_tab = open_tab.clone();
                                            Callback::from(move |next: Option<(String, String)>| {
                                                selected_db_table.set(next.clone());
                                                if let Some((s, t)) = next {
                                                    open_tab.emit(AppTab::Table(s, t));
                                                } else {
                                                    open_tab.emit(AppTab::Databases);
                                                }
                                            })
                                        }}
                                        on_refresh={refresh_all.clone()}
                                        on_open_sql={open_sql_in_worksheet.clone()}
                                        on_open_dashboard={open_table_in_dashboard.clone()}
                                        on_navigate_upload={open_tab.reform(|_| AppTab::Upload)}
                                        on_notify={show_toast.clone()}
                                    />
                                }
                            },
                            AppTab::Upload => html! {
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
                            AppTab::History => html! {
                                <HistoryPage
                                    on_open_sql={open_sql_in_worksheet.clone()}
                                    on_notify={show_toast.clone()}
                                />
                            },
                        } }
                    </div>
                </main>
            </div>

            { if let Some((_, msg)) = (*toast).as_ref() {
                let toast_c = toast.clone();
                html! {
                    <div id="toast" style="display: block;" onclick={Callback::from(move |_| toast_c.set(None))} title="Click para cerrar">
                        <span class="row" style="gap: 8px;">
                            <span style="color: #4ade80; display: flex;">{ icon_check(14) }</span>
                            <span>{ msg }</span>
                        </span>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
