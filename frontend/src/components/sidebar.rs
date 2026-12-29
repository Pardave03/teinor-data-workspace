use std::collections::BTreeSet;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::api;
use crate::components::icons::{
    icon_bars, icon_bookmark, icon_chevron_down, icon_chevron_right, icon_clock, icon_database,
    icon_flow, icon_folder, icon_moon, icon_more, icon_panel_left, icon_plus, icon_search,
    icon_sort, icon_sun, icon_table, icon_upload,
};
use crate::models::{
    AppTab, DatabaseTreeResponse, ExplorerTab, HealthResponse, NavSection, WorkspaceFileRecord,
    WorkspaceFileSummary, WorkspaceFolderRecord, WorkspaceRecord,
};

#[derive(Properties, PartialEq)]
pub struct SidebarProps {
    pub active_tab: AppTab,
    pub active_nav: NavSection,
    pub panel_open: bool,
    pub explorer_tab: ExplorerTab,
    pub search_open: bool,
    pub dark_mode: bool,
    pub health: Option<HealthResponse>,
    pub db_tree: Option<DatabaseTreeResponse>,
    pub db_loading: bool,
    pub active_ws_link: Option<(i64, i64)>,
    pub ws_refresh_tick: u32,
    pub selected_ws_id: Option<i64>,
    pub on_select_ws: Callback<Option<i64>>,
    pub on_ws_data_changed: Callback<()>,
    pub on_toggle_panel: Callback<()>,
    pub on_set_panel: Callback<(bool, ExplorerTab)>,
    pub on_toggle_search: Callback<()>,
    pub on_toggle_theme: Callback<()>,
    pub on_refresh_all: Callback<()>,
    pub on_open_tab: Callback<AppTab>,
    pub on_new_worksheet: Callback<()>,
    pub on_open_table: Callback<(String, String)>,
    pub on_open_workspace_file: Callback<(WorkspaceRecord, WorkspaceFileRecord)>,
    pub on_notify: Callback<String>,
}

struct PanelTreeCtx<'a> {
    ws: &'a WorkspaceRecord,
    folders: &'a [WorkspaceFolderRecord],
    files: &'a [WorkspaceFileSummary],
    open_folders: &'a BTreeSet<i64>,
    q: &'a str,
    asc: bool,
    active_ws_link: Option<(i64, i64)>,
    on_toggle_folder: &'a Callback<i64>,
    on_open_file: &'a Callback<(WorkspaceRecord, i64)>,
}

fn panel_folder_matches(ctx: &PanelTreeCtx<'_>, folder_id: i64) -> bool {
    if ctx.q.is_empty() {
        return true;
    }
    if ctx
        .folders
        .iter()
        .find(|f| f.id == folder_id)
        .map(|f| f.name.to_lowercase().contains(ctx.q))
        .unwrap_or(false)
    {
        return true;
    }
    if ctx
        .files
        .iter()
        .any(|f| f.folder_id == Some(folder_id) && f.name.to_lowercase().contains(ctx.q))
    {
        return true;
    }
    ctx.folders
        .iter()
        .any(|c| c.parent_folder_id == Some(folder_id) && panel_folder_matches(ctx, c.id))
}

fn render_panel_file(ctx: &PanelTreeCtx<'_>, file: &WorkspaceFileSummary, depth: usize) -> Html {
    let active = ctx
        .active_ws_link
        .map(|(wid, fid)| wid == file.workspace_id && fid == file.id)
        .unwrap_or(false);
    let indent = 8 + depth.min(5) * 18;
    let ws = ctx.ws.clone();
    let fid = file.id;
    let on_open = ctx.on_open_file.clone();
    html! {
        <div
            class={if active { "tr on" } else { "tr" }}
            style={format!("padding-left: {indent}px;")}
            onclick={Callback::from(move |_| on_open.emit((ws.clone(), fid)))}
            title={file.name.clone()}
        >
            <span class="sq">{ "SQL" }</span>
            <span class="truncate" style="flex: 1;">{ &file.name }</span>
        </div>
    }
}

fn render_panel_branch(ctx: &PanelTreeCtx<'_>, parent_id: Option<i64>, depth: usize) -> Html {
    let mut subfolders: Vec<&WorkspaceFolderRecord> = ctx
        .folders
        .iter()
        .filter(|f| f.parent_folder_id == parent_id && panel_folder_matches(ctx, f.id))
        .collect();
    subfolders.sort_by(|a, b| {
        let ord = a.name.to_lowercase().cmp(&b.name.to_lowercase());
        if ctx.asc { ord } else { ord.reverse() }
    });

    let mut branch_files: Vec<&WorkspaceFileSummary> = ctx
        .files
        .iter()
        .filter(|f| {
            f.folder_id == parent_id
                && (ctx.q.is_empty() || f.name.to_lowercase().contains(ctx.q))
        })
        .collect();
    branch_files.sort_by(|a, b| {
        let ord = a.name.to_lowercase().cmp(&b.name.to_lowercase());
        if ctx.asc { ord } else { ord.reverse() }
    });

    html! {
        <>
            { for subfolders.into_iter().map(|folder| {
                let fid = folder.id;
                let is_open = ctx.open_folders.contains(&fid) || !ctx.q.is_empty();
                let indent = 8 + depth.min(5) * 18;
                let on_toggle = ctx.on_toggle_folder.clone();
                html! {
                    <div>
                        <div
                            class="tr"
                            style={format!("padding-left: {indent}px;")}
                            onclick={Callback::from(move |_| on_toggle.emit(fid))}
                            title={folder.name.clone()}
                        >
                            { if is_open { icon_chevron_down(14) } else { icon_chevron_right(14) } }
                            { icon_folder(14) }
                            <span class="truncate" style="flex: 1;">{ &folder.name }</span>
                        </div>
                        { if is_open {
                            render_panel_branch(ctx, Some(fid), depth + 1)
                        } else { html! {} } }
                    </div>
                }
            }) }
            { for branch_files.into_iter().map(|file| render_panel_file(ctx, file, depth)) }
        </>
    }
}

#[function_component(Sidebar)]
pub fn sidebar(props: &SidebarProps) -> Html {
    let menu = use_state(|| None::<&'static str>); // "ws" | "add" | "more"
    let rail_menu = use_state(|| None::<&'static str>); // "workspaces" | "data"
    let search_q = use_state(String::new);
    let sort_asc = use_state(|| true);

    // Workspaces live backend state
    let workspaces = use_state(Vec::<WorkspaceRecord>::new);
    let ws_folders = use_state(Vec::<WorkspaceFolderRecord>::new);
    let ws_files = use_state(Vec::<WorkspaceFileSummary>::new);
    let ws_loading = use_state(|| false);
    let ws_err = use_state(|| None::<String>);
    let open_ws_folders = use_state(BTreeSet::<i64>::new);
    let local_tick = use_state(|| 0u32);

    // Databases tree open state
    let open_catalog = use_state(|| true);
    let open_schemas = use_state(|| {
        let mut s = BTreeSet::new();
        s.insert("bronze".to_string());
        s.insert("silver".to_string());
        s.insert("gold".to_string());
        s
    });

    // Quick inline creator dialog in panel (for New SQL file / New folder / New workspace)
    let quick_mode = use_state(|| None::<&'static str>); // "file" | "folder" | "workspace"
    let quick_name = use_state(String::new);
    let quick_busy = use_state(|| false);

    // Load workspaces when panel opens, refresh tick changes, or backend finishes connecting
    {
        let workspaces = workspaces.clone();
        let cur_sel = props.selected_ws_id;
        let on_select_ws = props.on_select_ws.clone();
        let ws_err = ws_err.clone();
        let db_ok = props
            .health
            .as_ref()
            .map(|h| h.db_connected)
            .unwrap_or(false);
        let dep = (props.ws_refresh_tick, *local_tick, db_ok);
        use_effect_with(dep, move |_| {
            spawn_local(async move {
                match api::get_workspaces().await {
                    Ok(list) => {
                        ws_err.set(None);
                        if let Some(cur) = cur_sel {
                            if !list.iter().any(|w| w.id == cur) {
                                on_select_ws.emit(list.first().map(|w| w.id));
                            }
                        } else if let Some(first) = list.first() {
                            on_select_ws.emit(Some(first.id));
                        }
                        workspaces.set(list);
                    }
                    Err(e) => ws_err.set(Some(api::format_api_error(&e).to_string())),
                }
            });
            || ()
        });
    }

    // Reset expanded folders when switching workspace
    {
        let open_ws_folders = open_ws_folders.clone();
        use_effect_with(props.selected_ws_id, move |_| {
            open_ws_folders.set(BTreeSet::new());
            || ()
        });
    }

    // Load folders + files for selected workspace
    {
        let ws_id_opt = props.selected_ws_id;
        let ws_folders = ws_folders.clone();
        let ws_files = ws_files.clone();
        let ws_loading = ws_loading.clone();
        let ws_err = ws_err.clone();
        let open_ws_folders = open_ws_folders.clone();
        let dep = (ws_id_opt, props.ws_refresh_tick, *local_tick);
        use_effect_with(dep, move |(id_opt, _, _)| {
            if let Some(wid) = *id_opt {
                spawn_local(async move {
                    ws_loading.set(true);
                    let f_res = api::get_workspace_folders(wid).await;
                    let fi_res = api::get_workspace_files(wid).await;
                    match f_res {
                        Ok(folders) => {
                            if open_ws_folders.is_empty() {
                                let mut set = BTreeSet::new();
                                for f in &folders {
                                    if f.parent_folder_id.is_none() {
                                        set.insert(f.id);
                                    }
                                }
                                open_ws_folders.set(set);
                            }
                            ws_folders.set(folders);
                        }
                        Err(e) => ws_err.set(Some(api::format_api_error(&e).to_string())),
                    }
                    match fi_res {
                        Ok(files) => {
                            ws_files.set(files);
                            ws_err.set(None);
                        }
                        Err(e) => ws_err.set(Some(api::format_api_error(&e).to_string())),
                    }
                    ws_loading.set(false);
                });
            } else {
                ws_folders.set(Vec::new());
                ws_files.set(Vec::new());
            }
            || ()
        });
    }

    let on_toggle_ws_folder = {
        let open_ws_folders = open_ws_folders.clone();
        Callback::from(move |fid: i64| {
            let mut next = (*open_ws_folders).clone();
            if next.contains(&fid) {
                next.remove(&fid);
            } else {
                next.insert(fid);
            }
            open_ws_folders.set(next);
        })
    };

    let on_open_ws_file = {
        let cb = props.on_open_workspace_file.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |(ws, file_id): (WorkspaceRecord, i64)| {
            let cb = cb.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                match api::get_workspace_file(ws.id, file_id).await {
                    Ok(rec) => cb.emit((ws, rec)),
                    Err(e) => on_notify.emit(format!("No se pudo abrir archivo: {e}")),
                }
            });
        })
    };

    let on_quick_submit = {
        let quick_mode = quick_mode.clone();
        let quick_name = quick_name.clone();
        let quick_busy = quick_busy.clone();
        let cur_ws_id = props.selected_ws_id;
        let on_select_ws = props.on_select_ws.clone();
        let on_ws_data_changed = props.on_ws_data_changed.clone();
        let workspaces = workspaces.clone();
        let local_tick = local_tick.clone();
        let on_open_workspace_file = props.on_open_workspace_file.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(mode) = *quick_mode else { return };
            let raw = quick_name.trim().to_string();
            if raw.is_empty() {
                return;
            }
            if mode == "workspace" {
                let quick_mode = quick_mode.clone();
                let quick_name = quick_name.clone();
                let quick_busy = quick_busy.clone();
                let local_tick = local_tick.clone();
                let on_select_ws = on_select_ws.clone();
                let on_ws_data_changed = on_ws_data_changed.clone();
                let on_notify = on_notify.clone();
                spawn_local(async move {
                    quick_busy.set(true);
                    match api::create_workspace(&raw, "").await {
                        Ok(ws) => {
                            on_select_ws.emit(Some(ws.id));
                            quick_mode.set(None);
                            quick_name.set(String::new());
                            local_tick.set(local_tick.wrapping_add(1));
                            on_ws_data_changed.emit(());
                            on_notify.emit(format!("Workspace '{}' creado.", ws.name));
                        }
                        Err(err) => on_notify.emit(format!("Error al crear workspace: {err}")),
                    }
                    quick_busy.set(false);
                });
                return;
            }
            let Some(wid) = cur_ws_id else {
                on_notify.emit("Primero crea o selecciona un Workspace.".to_string());
                return;
            };
            let ws_opt = workspaces.iter().find(|w| w.id == wid).cloned();
            let quick_mode = quick_mode.clone();
            let quick_name = quick_name.clone();
            let quick_busy = quick_busy.clone();
            let local_tick = local_tick.clone();
            let on_ws_data_changed = on_ws_data_changed.clone();
            let on_open_workspace_file = on_open_workspace_file.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                quick_busy.set(true);
                if mode == "file" {
                    let fname = if raw.to_lowercase().ends_with(".sql") {
                        raw
                    } else {
                        format!("{raw}.sql")
                    };
                    match api::create_workspace_file(wid, &fname, "-- Nueva consulta SQL\n", None)
                        .await
                    {
                        Ok(rec) => {
                            quick_mode.set(None);
                            quick_name.set(String::new());
                            local_tick.set(local_tick.wrapping_add(1));
                            on_ws_data_changed.emit(());
                            on_notify.emit(format!("Archivo {fname} creado."));
                            if let Some(ws) = ws_opt {
                                on_open_workspace_file.emit((ws, rec));
                            }
                        }
                        Err(err) => on_notify.emit(format!("Error al crear archivo: {err}")),
                    }
                } else {
                    match api::create_workspace_folder(wid, &raw, None).await {
                        Ok(folder) => {
                            quick_mode.set(None);
                            quick_name.set(String::new());
                            local_tick.set(local_tick.wrapping_add(1));
                            on_ws_data_changed.emit(());
                            on_notify.emit(format!("Carpeta '{}' creada.", folder.name));
                        }
                        Err(err) => on_notify.emit(format!("Error al crear carpeta: {err}")),
                    }
                }
                quick_busy.set(false);
            });
        })
    };

    let db_ok = props
        .health
        .as_ref()
        .map(|h| h.db_connected)
        .unwrap_or(false);
    let db_name = props
        .health
        .as_ref()
        .map(|h| h.db_path.as_str())
        .unwrap_or("Desconectado");
    let dot_cls = if props.db_loading {
        "status-dot warn"
    } else if db_ok {
        "status-dot ok"
    } else {
        "status-dot err"
    };

    let current_ws = props
        .selected_ws_id
        .and_then(|id| workspaces.iter().find(|w| w.id == id))
        .cloned();
    let q_lower = search_q.trim().to_lowercase();

    let rail_btn = |title: &'static str, on: bool, icon: Html, onclick: Callback<MouseEvent>| {
        html! {
            <button
                class={if on { "rail-ico on" } else { "rail-ico" }}
                title={title}
                aria-label={title}
                onclick={onclick}
            >
                { icon }
            </button>
        }
    };

    let ws_group_active = (props.panel_open && props.explorer_tab == ExplorerTab::Workspaces)
        || matches!(
            props.active_nav,
            NavSection::Workspaces
                | NavSection::SavedQueries
                | NavSection::Dashboards
                | NavSection::Templates
        );
    let data_group_active = (props.panel_open && props.explorer_tab == ExplorerTab::Databases)
        || matches!(
            props.active_nav,
            NavSection::Databases | NavSection::Upload | NavSection::Pipelines
        );

    html! {
        <>
            { if rail_menu.is_some() {
                let rail_menu_c = rail_menu.clone();
                html! {
                    <div
                        class="popover-backdrop"
                        onclick={Callback::from(move |_| rail_menu_c.set(None))}
                    />
                }
            } else { html! {} } }

            <nav class="rail" aria-label="Navegación principal">
                <button
                    class="mk"
                    title="TEINOR DATA WORKSPACE — Inicio"
                    onclick={{
                        let cb = props.on_open_tab.clone();
                        let rail_menu = rail_menu.clone();
                        Callback::from(move |_| {
                            rail_menu.set(None);
                            cb.emit(AppTab::Home);
                        })
                    }}
                >
                    { "T" }
                </button>

                { rail_btn(
                    "Buscar",
                    props.panel_open && props.search_open,
                    icon_search(16),
                    {
                        let on_set_panel = props.on_set_panel.clone();
                        let on_toggle_search = props.on_toggle_search.clone();
                        let rail_menu = rail_menu.clone();
                        let panel_open = props.panel_open;
                        let explorer_tab = props.explorer_tab;
                        let search_open = props.search_open;
                        Callback::from(move |_| {
                            rail_menu.set(None);
                            if !panel_open {
                                on_set_panel.emit((true, explorer_tab));
                                if !search_open {
                                    on_toggle_search.emit(());
                                }
                            } else {
                                on_toggle_search.emit(());
                            }
                        })
                    },
                ) }

                { rail_btn(
                    "Historial",
                    props.active_nav == NavSection::History,
                    icon_clock(16),
                    {
                        let cb = props.on_open_tab.clone();
                        let rail_menu = rail_menu.clone();
                        Callback::from(move |_| {
                            rail_menu.set(None);
                            cb.emit(AppTab::History);
                        })
                    },
                ) }

                <div class="rel">
                    { rail_btn(
                        "Workspaces",
                        ws_group_active || *rail_menu == Some("workspaces"),
                        icon_panel_left(16),
                        {
                            let rail_menu = rail_menu.clone();
                            Callback::from(move |e: MouseEvent| {
                                e.stop_propagation();
                                rail_menu.set(if *rail_menu == Some("workspaces") {
                                    None
                                } else {
                                    Some("workspaces")
                                });
                            })
                        },
                    ) }
                    { if *rail_menu == Some("workspaces") {
                        html! {
                            <div class="rail-flyout" onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}>
                                <div class="rail-flyout-hd">{ "Workspaces" }</div>
                                <div
                                    class={if props.panel_open && props.explorer_tab == ExplorerTab::Workspaces { "rail-flyout-item on" } else { "rail-flyout-item" }}
                                    onclick={{
                                        let on_set_panel = props.on_set_panel.clone();
                                        let rail_menu = rail_menu.clone();
                                        Callback::from(move |_| {
                                            rail_menu.set(None);
                                            on_set_panel.emit((true, ExplorerTab::Workspaces));
                                        })
                                    }}
                                >
                                    { icon_panel_left(14) }
                                    <span>{ "Explorador" }</span>
                                </div>
                                <div
                                    class={if props.active_nav == NavSection::SavedQueries { "rail-flyout-item on" } else { "rail-flyout-item" }}
                                    onclick={{
                                        let cb = props.on_open_tab.clone();
                                        let rail_menu = rail_menu.clone();
                                        Callback::from(move |_| {
                                            rail_menu.set(None);
                                            cb.emit(AppTab::SavedQueries);
                                        })
                                    }}
                                >
                                    { icon_bookmark(14) }
                                    <span>{ "Guardadas" }</span>
                                </div>
                                <div
                                    class={if props.active_nav == NavSection::Dashboards { "rail-flyout-item on" } else { "rail-flyout-item" }}
                                    onclick={{
                                        let cb = props.on_open_tab.clone();
                                        let rail_menu = rail_menu.clone();
                                        Callback::from(move |_| {
                                            rail_menu.set(None);
                                            cb.emit(AppTab::Dashboards);
                                        })
                                    }}
                                >
                                    { icon_bars(14) }
                                    <span>{ "Dashboards" }</span>
                                </div>
                                <div
                                    class={if props.active_nav == NavSection::Templates { "rail-flyout-item on" } else { "rail-flyout-item" }}
                                    onclick={{
                                        let cb = props.on_open_tab.clone();
                                        let rail_menu = rail_menu.clone();
                                        Callback::from(move |_| {
                                            rail_menu.set(None);
                                            cb.emit(AppTab::Templates);
                                        })
                                    }}
                                >
                                    { icon_folder(14) }
                                    <span>{ "Templates" }</span>
                                </div>
                                <div class="pop-sep" />
                                <div
                                    class={if props.active_nav == NavSection::Workspaces { "rail-flyout-item on" } else { "rail-flyout-item" }}
                                    onclick={{
                                        let cb = props.on_open_tab.clone();
                                        let rail_menu = rail_menu.clone();
                                        Callback::from(move |_| {
                                            rail_menu.set(None);
                                            cb.emit(AppTab::Workspaces);
                                        })
                                    }}
                                >
                                    <span>{ "Administrar Workspaces" }</span>
                                </div>
                            </div>
                        }
                    } else { html! {} } }
                </div>

                <div class="rel">
                    { rail_btn(
                        "Datos",
                        data_group_active || *rail_menu == Some("data"),
                        icon_database(16),
                        {
                            let rail_menu = rail_menu.clone();
                            Callback::from(move |e: MouseEvent| {
                                e.stop_propagation();
                                rail_menu.set(if *rail_menu == Some("data") {
                                    None
                                } else {
                                    Some("data")
                                });
                            })
                        },
                    ) }
                    { if *rail_menu == Some("data") {
                        html! {
                            <div class="rail-flyout" onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}>
                                <div class="rail-flyout-hd">{ "Datos" }</div>
                                <div
                                    class={if props.active_nav == NavSection::Databases { "rail-flyout-item on" } else { "rail-flyout-item" }}
                                    onclick={{
                                        let on_set_panel = props.on_set_panel.clone();
                                        let on_open_tab = props.on_open_tab.clone();
                                        let rail_menu = rail_menu.clone();
                                        Callback::from(move |_| {
                                            rail_menu.set(None);
                                            on_set_panel.emit((true, ExplorerTab::Databases));
                                            on_open_tab.emit(AppTab::Databases);
                                        })
                                    }}
                                >
                                    { icon_database(14) }
                                    <span>{ "Bases de datos" }</span>
                                </div>
                                <div
                                    class={if props.active_nav == NavSection::Upload { "rail-flyout-item on" } else { "rail-flyout-item" }}
                                    onclick={{
                                        let cb = props.on_open_tab.clone();
                                        let rail_menu = rail_menu.clone();
                                        Callback::from(move |_| {
                                            rail_menu.set(None);
                                            cb.emit(AppTab::Upload);
                                        })
                                    }}
                                >
                                    { icon_upload(14) }
                                    <span>{ "Subir CSV" }</span>
                                </div>
                                <div
                                    class={if props.active_nav == NavSection::Pipelines { "rail-flyout-item on" } else { "rail-flyout-item" }}
                                    onclick={{
                                        let cb = props.on_open_tab.clone();
                                        let rail_menu = rail_menu.clone();
                                        Callback::from(move |_| {
                                            rail_menu.set(None);
                                            cb.emit(AppTab::Pipelines);
                                        })
                                    }}
                                >
                                    { icon_flow(14) }
                                    <span>{ "Pipelines" }</span>
                                </div>
                            </div>
                        }
                    } else { html! {} } }
                </div>

                <span style="flex: 1;" />

                <button
                    class="rail-ico"
                    title={format!("SQLite: {db_name} (click para reconectar)")}
                    onclick={props.on_refresh_all.reform(|_| ())}
                >
                    <span class={dot_cls} style="box-shadow: none;" />
                </button>

                <button
                    class="rail-ico"
                    title={if props.dark_mode { "Cambiar a modo claro" } else { "Cambiar a modo oscuro" }}
                    onclick={props.on_toggle_theme.reform(|_| ())}
                >
                    { if props.dark_mode { icon_sun(16) } else { icon_moon(16) } }
                </button>

                <div class="av" title="Data Engineer">{ "DE" }</div>
            </nav>

            { if props.panel_open {
                html! {
                    <aside class="panel" aria-label="Explorador">
                        { if menu.is_some() {
                            let menu_c = menu.clone();
                            html! {
                                <div
                                    class="popover-backdrop"
                                    onclick={Callback::from(move |_| menu_c.set(None))}
                                />
                            }
                        } else { html! {} } }

                        <div class="pt">
                            <b
                                class={if props.explorer_tab == ExplorerTab::Workspaces { "on" } else { "" }}
                                onclick={props.on_set_panel.reform(|_| (true, ExplorerTab::Workspaces))}
                            >
                                { "Workspaces" }
                            </b>
                            <b
                                class={if props.explorer_tab == ExplorerTab::Databases { "on" } else { "" }}
                                onclick={props.on_set_panel.reform(|_| (true, ExplorerTab::Databases))}
                            >
                                { "Datos" }
                            </b>
                            <span style="flex: 1;" />
                            <button
                                class="g icon-only"
                                title="Nuevo archivo SQL"
                                onclick={props.on_new_worksheet.reform(|_| ())}
                            >
                                { icon_plus(15) }
                            </button>
                            <button
                                class="g icon-only"
                                title="Buscar"
                                onclick={{
                                    let on_toggle_search = props.on_toggle_search.clone();
                                    let search_q = search_q.clone();
                                    let is_open = props.search_open;
                                    Callback::from(move |_| {
                                        if is_open {
                                            search_q.set(String::new());
                                        }
                                        on_toggle_search.emit(());
                                    })
                                }}
                            >
                                { icon_search(15) }
                            </button>
                        </div>

                        <div class="pb">
                            { if props.search_open {
                                html! {
                                    <input
                                        class="panel-search"
                                        placeholder={if props.explorer_tab == ExplorerTab::Workspaces { "Buscar archivos o carpetas…" } else { "Buscar tablas…" }}
                                        value={(*search_q).clone()}
                                        oninput={{
                                            let search_q = search_q.clone();
                                            Callback::from(move |e: InputEvent| {
                                                if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                    search_q.set(el.value());
                                                }
                                            })
                                        }}
                                    />
                                }
                            } else { html! {} } }

                            { if props.explorer_tab == ExplorerTab::Workspaces {
                                let ws_label = current_ws
                                    .as_ref()
                                    .map(|w| w.name.as_str())
                                    .unwrap_or("My Workspace");
                                html! {
                                    <>
                                        <div class="row-between" style="margin-bottom: 8px; gap: 4px;">
                                            <div class="rel" style="min-width: 0; flex: 1;">
                                                <button
                                                    class="g panel-ws-trigger"
                                                    onclick={{
                                                        let menu = menu.clone();
                                                        Callback::from(move |e: MouseEvent| {
                                                            e.stop_propagation();
                                                            menu.set(if *menu == Some("ws") { None } else { Some("ws") });
                                                        })
                                                    }}
                                                >
                                                    { icon_panel_left(14) }
                                                    <b class="truncate" style="font-weight: 600;">{ ws_label }</b>
                                                    { icon_chevron_down(13) }
                                                </button>
                                                { if *menu == Some("ws") {
                                                    html! {
                                                        <div class="pop" style="left: 0; right: auto; min-width: 210px;">
                                                            { if workspaces.is_empty() {
                                                                html! { <div class="it mut">{ "Sin workspaces creados" }</div> }
                                                            } else {
                                                                html! {
                                                                    <>
                                                                        { for workspaces.iter().map(|w| {
                                                                            let wid = w.id;
                                                                            let is_sel = props.selected_ws_id == Some(wid);
                                                                            let on_select_ws = props.on_select_ws.clone();
                                                                            let menu = menu.clone();
                                                                            html! {
                                                                                <div
                                                                                    class={if is_sel { "it on" } else { "it" }}
                                                                                    onclick={Callback::from(move |_| {
                                                                                        on_select_ws.emit(Some(wid));
                                                                                        menu.set(None);
                                                                                    })}
                                                                                >
                                                                                    <span class="truncate">{ &w.name }</span>
                                                                                    { if is_sel { html! { <span>{ "✓" }</span> } } else { html! {} } }
                                                                                </div>
                                                                            }
                                                                        }) }
                                                                    </>
                                                                }
                                                            } }
                                                            <div class="pop-sep" />
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let quick_mode = quick_mode.clone();
                                                                    let quick_name = quick_name.clone();
                                                                    let menu = menu.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        quick_name.set(String::new());
                                                                        quick_mode.set(Some("workspace"));
                                                                    })
                                                                }}
                                                            >
                                                                <span>{ "+ Nuevo Workspace" }</span>
                                                            </div>
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let on_open_tab = props.on_open_tab.clone();
                                                                    let menu = menu.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        on_open_tab.emit(AppTab::Workspaces);
                                                                    })
                                                                }}
                                                            >
                                                                <span>{ "Administrar Workspaces…" }</span>
                                                            </div>
                                                        </div>
                                                    }
                                                } else { html! {} } }
                                            </div>

                                            <div class="rel">
                                                <button
                                                    class="g icon-only"
                                                    title="Opciones de Workspace"
                                                    onclick={{
                                                        let menu = menu.clone();
                                                        Callback::from(move |e: MouseEvent| {
                                                            e.stop_propagation();
                                                            menu.set(if *menu == Some("more") { None } else { Some("more") });
                                                        })
                                                    }}
                                                >
                                                    { icon_more(15) }
                                                </button>
                                                { if *menu == Some("more") {
                                                    html! {
                                                        <div class="pop" style="right: 0; left: auto;">
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let on_open_tab = props.on_open_tab.clone();
                                                                    let menu = menu.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        on_open_tab.emit(AppTab::Workspaces);
                                                                    })
                                                                }}
                                                            >
                                                                { "Administrar Workspaces" }
                                                            </div>
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let local_tick = local_tick.clone();
                                                                    let menu = menu.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        local_tick.set(*local_tick + 1);
                                                                    })
                                                                }}
                                                            >
                                                                { "Recargar lista" }
                                                            </div>
                                                        </div>
                                                    }
                                                } else { html! {} } }
                                            </div>
                                        </div>

                                        <div class="row" style="margin-bottom: 8px; gap: 6px;">
                                            <div class="rel" style="flex: 1;">
                                                <button
                                                    class="panel-add-btn"
                                                    onclick={{
                                                        let menu = menu.clone();
                                                        Callback::from(move |e: MouseEvent| {
                                                            e.stop_propagation();
                                                            menu.set(if *menu == Some("add") { None } else { Some("add") });
                                                        })
                                                    }}
                                                >
                                                    { icon_plus(14) }
                                                    <span>{ "Nuevo" }</span>
                                                </button>
                                                { if *menu == Some("add") {
                                                    html! {
                                                        <div class="pop" style="left: 0; right: 0;">
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let menu = menu.clone();
                                                                    let quick_mode = quick_mode.clone();
                                                                    let quick_name = quick_name.clone();
                                                                    let has_ws = current_ws.is_some();
                                                                    let on_new_ws = props.on_new_worksheet.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        if has_ws {
                                                                            quick_name.set(String::new());
                                                                            quick_mode.set(Some("file"));
                                                                        } else {
                                                                            on_new_ws.emit(());
                                                                        }
                                                                    })
                                                                }}
                                                            >
                                                                { "Archivo SQL" }
                                                            </div>
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let menu = menu.clone();
                                                                    let quick_mode = quick_mode.clone();
                                                                    let quick_name = quick_name.clone();
                                                                    let has_ws = current_ws.is_some();
                                                                    let on_open_tab = props.on_open_tab.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        if has_ws {
                                                                            quick_name.set(String::new());
                                                                            quick_mode.set(Some("folder"));
                                                                        } else {
                                                                            on_open_tab.emit(AppTab::Workspaces);
                                                                        }
                                                                    })
                                                                }}
                                                            >
                                                                { "Carpeta" }
                                                            </div>
                                                            <div class="pop-sep" />
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let menu = menu.clone();
                                                                    let on_open_tab = props.on_open_tab.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        on_open_tab.emit(AppTab::Upload);
                                                                    })
                                                                }}
                                                            >
                                                                { "Subir CSV" }
                                                            </div>
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let menu = menu.clone();
                                                                    let on_open_tab = props.on_open_tab.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        on_open_tab.emit(AppTab::Dashboards);
                                                                    })
                                                                }}
                                                            >
                                                                { "Dashboard" }
                                                            </div>
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let menu = menu.clone();
                                                                    let on_open_tab = props.on_open_tab.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        on_open_tab.emit(AppTab::Templates);
                                                                    })
                                                                }}
                                                            >
                                                                { "Plantilla SQL" }
                                                            </div>
                                                            <div class="pop-sep" />
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let menu = menu.clone();
                                                                    let quick_mode = quick_mode.clone();
                                                                    let quick_name = quick_name.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        quick_name.set(String::new());
                                                                        quick_mode.set(Some("workspace"));
                                                                    })
                                                                }}
                                                            >
                                                                { "Nuevo Workspace" }
                                                            </div>
                                                            <div
                                                                class="it"
                                                                onclick={{
                                                                    let menu = menu.clone();
                                                                    let on_open_tab = props.on_open_tab.clone();
                                                                    Callback::from(move |_| {
                                                                        menu.set(None);
                                                                        on_open_tab.emit(AppTab::Workspaces);
                                                                    })
                                                                }}
                                                            >
                                                                { "Administrar Workspaces" }
                                                            </div>
                                                        </div>
                                                    }
                                                } else { html! {} } }
                                            </div>
                                            <button
                                                class="panel-sort-btn"
                                                title={if *sort_asc { "Orden A-Z (click para Z-A)" } else { "Orden Z-A (click para A-Z)" }}
                                                onclick={{
                                                    let sort_asc = sort_asc.clone();
                                                    Callback::from(move |_| sort_asc.set(!*sort_asc))
                                                }}
                                            >
                                                { icon_sort(14) }
                                            </button>
                                        </div>

                                        { if let Some(mode) = *quick_mode {
                                            html! {
                                                <form class="panel-quick-form" onsubmit={on_quick_submit}>
                                                    <input
                                                        class="panel-search"
                                                        style="margin-bottom: 6px;"
                                                        placeholder={match mode {
                                                            "file" => "nombre.sql",
                                                            "workspace" => "Nombre del workspace",
                                                            _ => "Nombre de carpeta",
                                                        }}
                                                        value={(*quick_name).clone()}
                                                        oninput={{
                                                            let quick_name = quick_name.clone();
                                                            Callback::from(move |e: InputEvent| {
                                                                if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                                    quick_name.set(el.value());
                                                                }
                                                            })
                                                        }}
                                                    />
                                                    <div class="row" style="gap: 6px;">
                                                        <button class="btn-pri" style="flex: 1; justify-content: center; height: 26px; font-size: 12px;" type="submit" disabled={*quick_busy}>
                                                            { match mode {
                                                                "file" => "Crear SQL",
                                                                "workspace" => "Crear WS",
                                                                _ => "Crear",
                                                            } }
                                                        </button>
                                                        <button
                                                            style="height: 26px; font-size: 12px;"
                                                            type="button"
                                                            onclick={{
                                                                let quick_mode = quick_mode.clone();
                                                                Callback::from(move |_| quick_mode.set(None))
                                                            }}
                                                        >
                                                            { "Cancelar" }
                                                        </button>
                                                    </div>
                                                </form>
                                            }
                                        } else { html! {} } }

                                        { if let Some(err) = (*ws_err).as_ref() {
                                            html! {
                                                <div class="panel-note err">{ err }</div>
                                            }
                                        } else if *ws_loading {
                                            html! {
                                                <div class="panel-note">{ "Cargando archivos…" }</div>
                                            }
                                        } else if let Some(ws) = current_ws.as_ref() {
                                            if ws_folders.is_empty() && ws_files.is_empty() {
                                                html! {
                                                    <div class="panel-note">
                                                        { "Workspace vacío. Usa «Add new» para crear tu primer archivo SQL o carpeta." }
                                                    </div>
                                                }
                                            } else {
                                                let ctx = PanelTreeCtx {
                                                    ws,
                                                    folders: &ws_folders,
                                                    files: &ws_files,
                                                    open_folders: &open_ws_folders,
                                                    q: &q_lower,
                                                    asc: *sort_asc,
                                                    active_ws_link: props.active_ws_link,
                                                    on_toggle_folder: &on_toggle_ws_folder,
                                                    on_open_file: &on_open_ws_file,
                                                };
                                                render_panel_branch(&ctx, None, 0)
                                            }
                                        } else {
                                            html! {
                                                <div class="panel-note">
                                                    <div>{ "Aún no hay workspaces guardados." }</div>
                                                    <button
                                                        style="margin-top: 8px; width: 100%; justify-content: center;"
                                                        onclick={props.on_open_tab.reform(|_| AppTab::Workspaces)}
                                                    >
                                                        { "Crear o abrir Workspaces" }
                                                    </button>
                                                </div>
                                            }
                                        } }
                                    </>
                                }
                            } else {
                                // Databases tab (real db_tree: bronze / silver / gold)
                                html! {
                                    <>
                                        <button
                                            class="panel-add-btn"
                                            style="margin-bottom: 8px;"
                                            onclick={props.on_open_tab.reform(|_| AppTab::Databases)}
                                        >
                                            { icon_database(13) }
                                            <span>{ "Ver catálogo / Crear tabla" }</span>
                                        </button>

                                        <div
                                            class="tr"
                                            onclick={{
                                                let open_catalog = open_catalog.clone();
                                                Callback::from(move |_| open_catalog.set(!*open_catalog))
                                            }}
                                        >
                                            { if *open_catalog { icon_chevron_down(14) } else { icon_chevron_right(14) } }
                                            { icon_database(14) }
                                            <span style="font-weight: 500;">{ db_name }</span>
                                        </div>

                                        { if *open_catalog {
                                            html! {
                                                <>
                                                    { for ["bronze", "silver", "gold"].into_iter().map(|schema| {
                                                        let all_tables = props
                                                            .db_tree
                                                            .as_ref()
                                                            .map(|t| t.tables_for(schema).to_vec())
                                                            .unwrap_or_default();
                                                        let filtered: Vec<String> = all_tables
                                                            .into_iter()
                                                            .filter(|t| q_lower.is_empty() || t.to_lowercase().contains(&q_lower) || schema.contains(&q_lower))
                                                            .collect();
                                                        let is_open = open_schemas.contains(schema) || !q_lower.is_empty();
                                                        let schema_key = schema.to_string();
                                                        let toggle_schema = {
                                                            let open_schemas = open_schemas.clone();
                                                            let sk = schema_key.clone();
                                                            Callback::from(move |_| {
                                                                let mut next = (*open_schemas).clone();
                                                                if next.contains(&sk) {
                                                                    next.remove(&sk);
                                                                } else {
                                                                    next.insert(sk.clone());
                                                                }
                                                                open_schemas.set(next);
                                                            })
                                                        };
                                                        let count = filtered.len();
                                                        html! {
                                                            <div>
                                                                <div class="tr" style="padding-left: 24px;" onclick={toggle_schema}>
                                                                    { if is_open { icon_chevron_down(14) } else { icon_chevron_right(14) } }
                                                                    { icon_folder(14) }
                                                                    <span style="flex: 1;">{ schema }</span>
                                                                    <span class="mut" style="font-size: 11px;">{ count }</span>
                                                                </div>
                                                                { if is_open {
                                                                    if filtered.is_empty() {
                                                                        html! {
                                                                            <div class="panel-note" style="padding: 4px 12px 4px 54px; font-size: 11.5px;">
                                                                                { "Sin tablas" }
                                                                            </div>
                                                                        }
                                                                    } else {
                                                                        html! {
                                                                            <>
                                                                                { for filtered.into_iter().map(|tbl| {
                                                                                    let active = matches!(
                                                                                        &props.active_tab,
                                                                                        AppTab::Table(s, t) if s == schema && t == &tbl
                                                                                    );
                                                                                    let s_c = schema.to_string();
                                                                                    let t_c = tbl.clone();
                                                                                    let open_cb = props.on_open_table.reform(move |_| (s_c.clone(), t_c.clone()));
                                                                                    html! {
                                                                                        <div
                                                                                            class={if active { "tr on" } else { "tr" }}
                                                                                            style="padding-left: 48px;"
                                                                                            onclick={open_cb}
                                                                                            title={format!("{schema}.{tbl}")}
                                                                                        >
                                                                                            { icon_table(14) }
                                                                                            <span class="truncate">{ tbl }</span>
                                                                                        </div>
                                                                                    }
                                                                                }) }
                                                                            </>
                                                                        }
                                                                    }
                                                                } else { html! {} } }
                                                            </div>
                                                        }
                                                    }) }
                                                </>
                                            }
                                        } else { html! {} } }
                                    </>
                                }
                            } }
                        </div>
                    </aside>
                }
            } else { html! {} } }
        </>
    }
}
