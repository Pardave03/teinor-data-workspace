use std::collections::{BTreeMap, BTreeSet};
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::api;
use crate::charts::{ChartKind, SvgChart};
use crate::components::data_grid::DataGrid;
use crate::components::icons::{
    icon_alert, icon_bookmark, icon_chart_bar, icon_chart_line, icon_chevron_down,
    icon_chevron_right, icon_close, icon_copy, icon_database, icon_edit, icon_folder, icon_layers,
    icon_panel_left, icon_play, icon_plus, icon_refresh, icon_save, icon_search, icon_table,
    icon_trash, icon_worksheet,
};
use crate::models::{
    copy_text_to_clipboard, flatten_folder_tree, folder_path_label, format_int_commas,
    is_json_null, json_as_f64, json_cell_to_string, DatabaseTreeResponse, EditorSaveOutcome,
    LabelValueItem, QueryExecuteResponse, QueryExplainResponse, SavedQueryRecord,
    TableDetailResponse, WorkspaceFileLink, WorkspaceFileRecord, WorkspaceFileSummary,
    WorkspaceFolderRecord, WorkspaceRecord, WorksheetTab,
};

#[derive(Clone, Debug, PartialEq)]
struct EditorSaveConflict {
    workspace_id: i64,
    workspace_name: String,
    file_id: i64,
    file_name: String,
    expected_updated_at: String,
    current_updated_at: String,
    message: String,
}

struct WsTreeRenderCtx<'a> {
    ws: &'a WorkspaceRecord,
    folders: &'a [WorkspaceFolderRecord],
    files: &'a [WorkspaceFileSummary],
    open_folders: &'a BTreeSet<i64>,
    filter_term: &'a str,
    active_link: Option<&'a WorkspaceFileLink>,
    on_toggle_folder: &'a Callback<i64>,
    on_open_file: &'a Callback<(WorkspaceRecord, i64)>,
    on_dup_file: &'a Callback<(i64, i64)>,
}

fn folder_subtree_matches(
    ctx: &WsTreeRenderCtx<'_>,
    folder_id: i64,
) -> bool {
    if ctx.filter_term.is_empty() {
        return true;
    }
    if ctx
        .folders
        .iter()
        .find(|f| f.id == folder_id)
        .map(|f| f.name.to_lowercase().contains(ctx.filter_term))
        .unwrap_or(false)
    {
        return true;
    }
    if ctx
        .files
        .iter()
        .any(|f| f.folder_id == Some(folder_id) && f.name.to_lowercase().contains(ctx.filter_term))
    {
        return true;
    }
    ctx.folders
        .iter()
        .any(|child| child.parent_folder_id == Some(folder_id) && folder_subtree_matches(ctx, child.id))
}

fn render_ws_file_row(
    ctx: &WsTreeRenderCtx<'_>,
    file: &WorkspaceFileSummary,
    depth: usize,
) -> Html {
    let is_open_tab = ctx
        .active_link
        .map(|l| l.workspace_id == file.workspace_id && l.file_id == file.id)
        .unwrap_or(false);
    let indent = 6 + depth.min(5) * 14;
    let ws_c = ctx.ws.clone();
    let fid = file.id;
    let wsid = file.workspace_id;
    let on_open = ctx.on_open_file.clone();
    let on_dup = ctx.on_dup_file.clone();
    html! {
        <div
            class={if is_open_tab { "tree-row active" } else { "tree-row" }}
            style={format!("padding-left: {indent}px;")}
            onclick={Callback::from(move |_| on_open.emit((ws_c.clone(), fid)))}
            title={format!("Creado: {} · Modificado: {}", file.created_at, file.updated_at)}
        >
            <span style="color: var(--brand); display: flex;">{ icon_worksheet(12) }</span>
            <span class="mono truncate" style="font-size: 11.5px; flex: 1;">{ &file.name }</span>
            <span class="tree-row-actions">
                <button
                    class="icon-btn icon-btn-sm"
                    title="Duplicar archivo"
                    onclick={Callback::from(move |e: MouseEvent| {
                        e.stop_propagation();
                        on_dup.emit((wsid, fid));
                    })}
                >
                    { icon_copy(11) }
                </button>
            </span>
        </div>
    }
}

fn render_ws_branch(
    ctx: &WsTreeRenderCtx<'_>,
    parent_id: Option<i64>,
    depth: usize,
) -> Html {
    let mut subfolders: Vec<&WorkspaceFolderRecord> = ctx
        .folders
        .iter()
        .filter(|f| f.parent_folder_id == parent_id && folder_subtree_matches(ctx, f.id))
        .collect();
    subfolders.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));

    let branch_files: Vec<&WorkspaceFileSummary> = ctx
        .files
        .iter()
        .filter(|f| {
            f.folder_id == parent_id
                && (ctx.filter_term.is_empty() || f.name.to_lowercase().contains(ctx.filter_term))
        })
        .collect();

    html! {
        <>
            { for subfolders.into_iter().map(|folder| {
                let fid = folder.id;
                let is_open = ctx.open_folders.contains(&fid) || !ctx.filter_term.is_empty();
                let indent = 4 + depth.min(5) * 14;
                let on_toggle = ctx.on_toggle_folder.clone();
                html! {
                    <div>
                        <button
                            class="tree-row"
                            style={format!("padding-left: {indent}px;")}
                            onclick={Callback::from(move |_| on_toggle.emit(fid))}
                        >
                            <span class="muted">
                                { if is_open { icon_chevron_down(11) } else { icon_chevron_right(11) } }
                            </span>
                            <span style="color: var(--brand); display: flex;">{ icon_folder(12) }</span>
                            <span class="truncate" style="font-size: 11.5px; font-weight: 600; flex: 1;">{ &folder.name }</span>
                        </button>
                        { if is_open {
                            render_ws_branch(ctx, Some(fid), depth + 1)
                        } else { html! {} } }
                    </div>
                }
            }) }
            { for branch_files.into_iter().map(|file| render_ws_file_row(ctx, file, depth)) }
        </>
    }
}

#[derive(Properties, PartialEq)]
pub struct SqlEditorProps {
    pub worksheet: WorksheetTab,
    pub db_tree: Option<DatabaseTreeResponse>,
    pub ws_refresh_tick: u32,
    pub global_panel_open: bool,
    pub on_close_global_panel: Callback<()>,
    pub on_change_sql: Callback<String>,
    pub on_open_table: Callback<(String, String)>,
    pub on_open_workspace_file: Callback<(WorkspaceRecord, WorkspaceFileRecord)>,
    pub on_link_worksheet_to_file: Callback<(String, WorkspaceFileLink)>,
    pub on_navigate_workspaces: Callback<()>,
    pub on_refresh_db: Callback<()>,
    pub on_notify: Callback<String>,
}

#[function_component(SqlEditorPage)]
pub fn sql_editor_page(props: &SqlEditorProps) -> Html {
    let browser_open = use_state(|| !props.global_panel_open);
    {
        let browser_open = browser_open.clone();
        use_effect_with(props.global_panel_open, move |global_open| {
            if *global_open {
                browser_open.set(false);
            }
            || ()
        });
    }
    let browser_tab = use_state(|| "objects"); // "objects" | "workspaces" | "saved"
    let tree_filter = use_state(String::new);
    let open_schemas = use_state(|| {
        let mut s = BTreeSet::new();
        s.insert("bronze".to_string());
        s.insert("silver".to_string());
        s.insert("gold".to_string());
        s
    });
    let expanded_tables = use_state(BTreeSet::<String>::new);
    let table_cache = use_state(BTreeMap::<String, TableDetailResponse>::new);

    // Saved queries (backed by /api/saved-queries)
    let saved_queries = use_state(Vec::<SavedQueryRecord>::new);
    let saved_tick = use_state(|| 0u32);
    let saved_loading = use_state(|| false);
    let saved_err = use_state(|| None::<String>);

    // Workspaces browser & file save/update state (backed by /api/workspaces)
    let ws_list = use_state(Vec::<WorkspaceRecord>::new);
    let ws_tick = use_state(|| 0u32);
    let ws_loading = use_state(|| false);
    let ws_err = use_state(|| None::<String>);
    let selected_ws_id = use_state(|| {
        props
            .worksheet
            .workspace_link
            .as_ref()
            .map(|l| l.workspace_id)
    });
    let ws_files = use_state(Vec::<WorkspaceFileSummary>::new);
    let ws_folders = use_state(Vec::<WorkspaceFolderRecord>::new);
    let open_ws_folders = use_state(BTreeSet::<i64>::new);
    let ws_files_tick = use_state(|| 0u32);
    let ws_files_loading = use_state(|| false);
    let ws_files_err = use_state(|| None::<String>);
    let saving_ws_file = use_state(|| false);

    // Save-to-Workspace modal (for unlinked worksheets)
    let ws_save_modal_open = use_state(|| false);
    let ws_save_target_id = use_state(|| None::<i64>);
    let ws_save_folders = use_state(Vec::<WorkspaceFolderRecord>::new);
    let ws_save_folder_id = use_state(|| None::<i64>);
    let ws_save_new_ws_name = use_state(|| "My Workspace".to_string());
    let ws_save_filename = use_state(String::new);
    let ws_save_err = use_state(|| None::<String>);
    let ws_conflict = use_state(|| None::<EditorSaveConflict>);
    let resolving_conflict = use_state(|| false);

    // Save/Edit query modal state
    let save_modal_open = use_state(|| false);
    let editing_saved_id = use_state(|| None::<i64>);
    let save_name = use_state(String::new);
    let save_folder = use_state(|| "General".to_string());
    let save_desc = use_state(String::new);
    let saving_query = use_state(|| false);
    let save_form_err = use_state(|| None::<String>);

    // Execution & Query Profile state
    let row_limit = use_state(|| 500usize);
    let running = use_state(|| false);
    let explaining = use_state(|| false);
    let result = use_state(|| None::<QueryExecuteResponse>);
    let profile = use_state(|| None::<QueryExplainResponse>);
    let error = use_state(|| None::<String>);
    let result_tab = use_state(|| "table"); // "table" | "chart" | "profile"
    let chart_x_idx = use_state(|| 0usize);
    let chart_y_idx = use_state(|| 1usize);
    let chart_kind = use_state(|| ChartKind::Bar);

    {
        let tick = *saved_tick;
        let saved_queries = saved_queries.clone();
        let saved_loading = saved_loading.clone();
        let saved_err = saved_err.clone();
        use_effect_with(tick, move |_| {
            spawn_local(async move {
                saved_loading.set(true);
                saved_err.set(None);
                match api::get_saved_queries().await {
                    Ok(list) => saved_queries.set(list),
                    Err(e) => saved_err.set(Some(e)),
                }
                saved_loading.set(false);
            });
            || ()
        });
    }

    {
        let tick = (*ws_tick, props.ws_refresh_tick, *ws_save_modal_open);
        let ws_list = ws_list.clone();
        let ws_loading = ws_loading.clone();
        let ws_err = ws_err.clone();
        let selected_ws_id = selected_ws_id.clone();
        let ws_save_target_id = ws_save_target_id.clone();
        use_effect_with(tick, move |_| {
            spawn_local(async move {
                ws_loading.set(true);
                ws_err.set(None);
                match api::get_workspaces().await {
                    Ok(list) => {
                        let keep = (*selected_ws_id)
                            .filter(|id| list.iter().any(|w| w.id == *id));
                        if keep.is_none() {
                            selected_ws_id.set(list.first().map(|w| w.id));
                        }
                        if ws_save_target_id.is_none() {
                            ws_save_target_id.set(list.first().map(|w| w.id));
                        }
                        ws_list.set(list);
                    }
                    Err(e) => {
                        ws_err.set(Some(e));
                        ws_list.set(Vec::new());
                    }
                }
                ws_loading.set(false);
            });
            || ()
        });
    }

    {
        let sel_id = *selected_ws_id;
        let tick = (*ws_files_tick, props.ws_refresh_tick);
        let ws_files = ws_files.clone();
        let ws_folders = ws_folders.clone();
        let ws_files_loading = ws_files_loading.clone();
        let ws_files_err = ws_files_err.clone();
        use_effect_with((sel_id, tick), move |(id_opt, _)| {
            if let Some(ws_id) = *id_opt {
                spawn_local(async move {
                    ws_files_loading.set(true);
                    ws_files_err.set(None);
                    match api::get_workspace_folders(ws_id).await {
                        Ok(flist) => ws_folders.set(flist),
                        Err(_) => ws_folders.set(Vec::new()),
                    }
                    match api::get_workspace_files(ws_id).await {
                        Ok(list) => ws_files.set(list),
                        Err(e) => {
                            ws_files_err.set(Some(e));
                            ws_files.set(Vec::new());
                        }
                    }
                    ws_files_loading.set(false);
                });
            } else {
                ws_folders.set(Vec::new());
                ws_files.set(Vec::new());
            }
            || ()
        });
    }

    {
        let target_id = *ws_save_target_id;
        let modal_open = *ws_save_modal_open;
        let ws_save_folders = ws_save_folders.clone();
        let ws_save_folder_id = ws_save_folder_id.clone();
        use_effect_with((target_id, modal_open), move |(id_opt, is_open)| {
            if *is_open {
                if let Some(ws_id) = *id_opt {
                    spawn_local(async move {
                        match api::get_workspace_folders(ws_id).await {
                            Ok(flist) => {
                                if let Some(fid) = *ws_save_folder_id {
                                    if !flist.iter().any(|f| f.id == fid) {
                                        ws_save_folder_id.set(None);
                                    }
                                }
                                ws_save_folders.set(flist);
                            }
                            Err(_) => {
                                ws_save_folders.set(Vec::new());
                                ws_save_folder_id.set(None);
                            }
                        }
                    });
                } else {
                    ws_save_folders.set(Vec::new());
                    ws_save_folder_id.set(None);
                }
            }
            || ()
        });
    }

    let trigger_run = {
        let sql_text = props.worksheet.sql.clone();
        let limit_val = *row_limit;
        let running = running.clone();
        let result = result.clone();
        let profile = profile.clone();
        let error = error.clone();
        let result_tab = result_tab.clone();
        let chart_x_idx = chart_x_idx.clone();
        let chart_y_idx = chart_y_idx.clone();
        Callback::from(move |_| {
            let trimmed = sql_text.trim().to_string();
            if trimmed.is_empty() {
                error.set(Some(
                    "Escribe una consulta SQL (SELECT o WITH) antes de ejecutar.".to_string(),
                ));
                return;
            }
            let running = running.clone();
            let result = result.clone();
            let profile = profile.clone();
            let error = error.clone();
            let result_tab = result_tab.clone();
            let chart_x_idx = chart_x_idx.clone();
            let chart_y_idx = chart_y_idx.clone();
            spawn_local(async move {
                running.set(true);
                error.set(None);
                match api::execute_query(&trimmed, limit_val).await {
                    Ok(res) => {
                        let mut first_num = None;
                        let mut first_lbl = None;
                        for (idx, _) in res.columns.iter().enumerate() {
                            let is_num = res.rows.iter().take(20).any(|r| {
                                r.get(idx).map(|v| v.is_number()).unwrap_or(false)
                            });
                            if is_num && first_num.is_none() {
                                first_num = Some(idx);
                            } else if !is_num && first_lbl.is_none() {
                                first_lbl = Some(idx);
                            }
                        }
                        if let Some(x) = first_lbl.or(Some(0)) {
                            chart_x_idx.set(x);
                        }
                        if let Some(y) = first_num {
                            chart_y_idx.set(y);
                        }
                        result.set(Some(res));
                        result_tab.set("table");
                        if let Ok(exp) = api::explain_query(&trimmed).await {
                            profile.set(Some(exp));
                        } else {
                            profile.set(None);
                        }
                    }
                    Err(err) => {
                        result.set(None);
                        profile.set(None);
                        error.set(Some(err));
                    }
                }
                running.set(false);
            });
        })
    };

    let trigger_explain = {
        let sql_text = props.worksheet.sql.clone();
        let explaining = explaining.clone();
        let profile = profile.clone();
        let error = error.clone();
        let result_tab = result_tab.clone();
        Callback::from(move |_| {
            let trimmed = sql_text.trim().to_string();
            if trimmed.is_empty() {
                error.set(Some("Escribe una consulta SQL para ver su plan de ejecución.".to_string()));
                return;
            }
            let explaining = explaining.clone();
            let profile = profile.clone();
            let error = error.clone();
            let result_tab = result_tab.clone();
            spawn_local(async move {
                explaining.set(true);
                error.set(None);
                match api::explain_query(&trimmed).await {
                    Ok(exp) => {
                        profile.set(Some(exp));
                        result_tab.set("profile");
                    }
                    Err(err) => error.set(Some(err)),
                }
                explaining.set(false);
            });
        })
    };

    let open_save_new = {
        let save_modal_open = save_modal_open.clone();
        let editing_saved_id = editing_saved_id.clone();
        let save_name = save_name.clone();
        let save_folder = save_folder.clone();
        let save_desc = save_desc.clone();
        let save_form_err = save_form_err.clone();
        let default_title = props.worksheet.title.clone();
        Callback::from(move |_| {
            editing_saved_id.set(None);
            save_name.set(default_title.clone());
            save_folder.set("General".to_string());
            save_desc.set(String::new());
            save_form_err.set(None);
            save_modal_open.set(true);
        })
    };

    let on_save_submit = {
        let editing_saved_id = editing_saved_id.clone();
        let save_name = save_name.clone();
        let save_folder = save_folder.clone();
        let save_desc = save_desc.clone();
        let sql_text = props.worksheet.sql.clone();
        let saving_query = saving_query.clone();
        let save_form_err = save_form_err.clone();
        let save_modal_open = save_modal_open.clone();
        let saved_tick = saved_tick.clone();
        let browser_tab = browser_tab.clone();
        let browser_open = browser_open.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let name = save_name.trim().to_string();
            let folder = if save_folder.trim().is_empty() {
                "General".to_string()
            } else {
                save_folder.trim().to_string()
            };
            let desc = save_desc.trim().to_string();
            let sql = sql_text.trim().to_string();
            if name.is_empty() || sql.is_empty() {
                save_form_err.set(Some("Indica un nombre y una consulta SQL válida.".to_string()));
                return;
            }
            let edit_id = *editing_saved_id;
            let saving_query = saving_query.clone();
            let save_form_err = save_form_err.clone();
            let save_modal_open = save_modal_open.clone();
            let saved_tick = saved_tick.clone();
            let browser_tab = browser_tab.clone();
            let browser_open = browser_open.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                saving_query.set(true);
                save_form_err.set(None);
                let res = match edit_id {
                    Some(id) => api::update_saved_query(id, &name, &folder, &desc, &sql).await,
                    None => api::create_saved_query(&name, &folder, &desc, &sql).await,
                };
                match res {
                    Ok(item) => {
                        save_modal_open.set(false);
                        saved_tick.set(*saved_tick + 1);
                        browser_open.set(true);
                        browser_tab.set("saved");
                        on_notify.emit(format!(
                            "Consulta '{}' {} en SQLite.",
                            item.name,
                            if edit_id.is_some() { "actualizada" } else { "guardada" }
                        ));
                    }
                    Err(err) => save_form_err.set(Some(err)),
                }
                saving_query.set(false);
            });
        })
    };

    let open_save_as_workspace = {
        let worksheet = props.worksheet.clone();
        let ws_save_modal_open = ws_save_modal_open.clone();
        let ws_save_filename = ws_save_filename.clone();
        let ws_save_target_id = ws_save_target_id.clone();
        let ws_save_folder_id = ws_save_folder_id.clone();
        let ws_save_err = ws_save_err.clone();
        let selected_ws_id = *selected_ws_id;
        Callback::from(move |_| {
            let suggested = if let Some(link) = worksheet.workspace_link.as_ref() {
                let stem = link
                    .file_name
                    .strip_suffix(".sql")
                    .or_else(|| link.file_name.strip_suffix(".SQL"))
                    .unwrap_or(&link.file_name);
                format!("{stem}_copia.sql")
            } else if worksheet.title.to_lowercase().ends_with(".sql") {
                worksheet.title.clone()
            } else {
                let clean = worksheet.title.trim().to_lowercase().replace(' ', "_");
                format!("{clean}.sql")
            };
            ws_save_filename.set(suggested);
            if let Some(link) = worksheet.workspace_link.as_ref() {
                ws_save_target_id.set(Some(link.workspace_id));
                ws_save_folder_id.set(link.folder_id);
            } else {
                if ws_save_target_id.is_none() {
                    ws_save_target_id.set(selected_ws_id);
                }
                ws_save_folder_id.set(None);
            }
            ws_save_err.set(None);
            ws_save_modal_open.set(true);
        })
    };

    let trigger_save_workspace_file = {
        let worksheet = props.worksheet.clone();
        let saving_ws_file = saving_ws_file.clone();
        let ws_files_tick = ws_files_tick.clone();
        let ws_conflict = ws_conflict.clone();
        let open_save_as_workspace = open_save_as_workspace.clone();
        let on_link = props.on_link_worksheet_to_file.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |_| {
            if let Some(link) = worksheet.workspace_link.clone() {
                let ws_tab_id = worksheet.id.clone();
                let next_sql = worksheet.sql.clone();
                let saving_ws_file = saving_ws_file.clone();
                let ws_files_tick = ws_files_tick.clone();
                let ws_conflict = ws_conflict.clone();
                let on_link = on_link.clone();
                let on_notify = on_notify.clone();
                spawn_local(async move {
                    saving_ws_file.set(true);
                    match api::save_workspace_editor_file(
                        link.workspace_id,
                        link.file_id,
                        &link.file_name,
                        &next_sql,
                        &link.updated_at,
                    )
                    .await
                    {
                        Ok(EditorSaveOutcome::Saved(updated)) => {
                            let new_link = WorkspaceFileLink {
                                workspace_id: updated.workspace_id,
                                workspace_name: link.workspace_name.clone(),
                                folder_id: updated.folder_id,
                                file_id: updated.id,
                                file_name: updated.name.clone(),
                                created_at: updated.created_at.clone(),
                                updated_at: updated.updated_at.clone(),
                            };
                            on_link.emit((ws_tab_id, new_link));
                            ws_files_tick.set(ws_files_tick.wrapping_add(1));
                            on_notify.emit(format!(
                                "Archivo '{}' guardado en Workspace.",
                                updated.name
                            ));
                        }
                        Ok(EditorSaveOutcome::Conflict {
                            message,
                            current_updated_at,
                        }) => {
                            ws_conflict.set(Some(EditorSaveConflict {
                                workspace_id: link.workspace_id,
                                workspace_name: link.workspace_name.clone(),
                                file_id: link.file_id,
                                file_name: link.file_name.clone(),
                                expected_updated_at: link.updated_at.clone(),
                                current_updated_at,
                                message,
                            }));
                        }
                        Err(err) => {
                            on_notify.emit(format!("Error al guardar en Workspace: {err}"));
                        }
                    }
                    saving_ws_file.set(false);
                });
            } else {
                open_save_as_workspace.emit(());
            }
        })
    };

    let on_conflict_reload = {
        let ws_conflict = ws_conflict.clone();
        let resolving_conflict = resolving_conflict.clone();
        let ws_tab_id = props.worksheet.id.clone();
        let on_change_sql = props.on_change_sql.clone();
        let on_link = props.on_link_worksheet_to_file.clone();
        let ws_files_tick = ws_files_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |_| {
            let Some(conf) = (*ws_conflict).clone() else {
                return;
            };
            let ws_conflict = ws_conflict.clone();
            let resolving_conflict = resolving_conflict.clone();
            let ws_tab_id = ws_tab_id.clone();
            let on_change_sql = on_change_sql.clone();
            let on_link = on_link.clone();
            let ws_files_tick = ws_files_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                resolving_conflict.set(true);
                match api::get_workspace_file(conf.workspace_id, conf.file_id).await {
                    Ok(fresh) => {
                        on_change_sql.emit(fresh.content.clone());
                        on_link.emit((
                            ws_tab_id,
                            WorkspaceFileLink {
                                workspace_id: fresh.workspace_id,
                                workspace_name: conf.workspace_name.clone(),
                                folder_id: fresh.folder_id,
                                file_id: fresh.id,
                                file_name: fresh.name.clone(),
                                created_at: fresh.created_at.clone(),
                                updated_at: fresh.updated_at.clone(),
                            },
                        ));
                        ws_files_tick.set(ws_files_tick.wrapping_add(1));
                        ws_conflict.set(None);
                        on_notify.emit(format!(
                            "Archivo '{}' recargado desde SQLite.",
                            fresh.name
                        ));
                    }
                    Err(err) => on_notify.emit(format!("Error al recargar archivo: {err}")),
                }
                resolving_conflict.set(false);
            });
        })
    };

    let on_conflict_overwrite = {
        let ws_conflict = ws_conflict.clone();
        let resolving_conflict = resolving_conflict.clone();
        let ws_tab_id = props.worksheet.id.clone();
        let next_sql = props.worksheet.sql.clone();
        let on_link = props.on_link_worksheet_to_file.clone();
        let ws_files_tick = ws_files_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |_| {
            let Some(conf) = (*ws_conflict).clone() else {
                return;
            };
            let ws_conflict = ws_conflict.clone();
            let resolving_conflict = resolving_conflict.clone();
            let ws_tab_id = ws_tab_id.clone();
            let next_sql = next_sql.clone();
            let on_link = on_link.clone();
            let ws_files_tick = ws_files_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                resolving_conflict.set(true);
                let expected = if conf.current_updated_at.trim().is_empty() {
                    conf.expected_updated_at.clone()
                } else {
                    conf.current_updated_at.clone()
                };
                match api::save_workspace_editor_file(
                    conf.workspace_id,
                    conf.file_id,
                    &conf.file_name,
                    &next_sql,
                    &expected,
                )
                .await
                {
                    Ok(EditorSaveOutcome::Saved(updated)) => {
                        on_link.emit((
                            ws_tab_id,
                            WorkspaceFileLink {
                                workspace_id: updated.workspace_id,
                                workspace_name: conf.workspace_name.clone(),
                                folder_id: updated.folder_id,
                                file_id: updated.id,
                                file_name: updated.name.clone(),
                                created_at: updated.created_at.clone(),
                                updated_at: updated.updated_at.clone(),
                            },
                        ));
                        ws_files_tick.set(ws_files_tick.wrapping_add(1));
                        ws_conflict.set(None);
                        on_notify.emit(format!(
                            "Archivo '{}' sobrescrito en Workspace.",
                            updated.name
                        ));
                    }
                    Ok(EditorSaveOutcome::Conflict {
                        message,
                        current_updated_at,
                    }) => {
                        ws_conflict.set(Some(EditorSaveConflict {
                            expected_updated_at: expected,
                            current_updated_at,
                            message,
                            ..conf
                        }));
                    }
                    Err(err) => on_notify.emit(format!("Error al sobrescribir: {err}")),
                }
                resolving_conflict.set(false);
            });
        })
    };

    let on_ws_save_submit = {
        let worksheet = props.worksheet.clone();
        let ws_list = ws_list.clone();
        let ws_save_target_id = ws_save_target_id.clone();
        let ws_save_folder_id = ws_save_folder_id.clone();
        let ws_save_new_ws_name = ws_save_new_ws_name.clone();
        let ws_save_filename = ws_save_filename.clone();
        let ws_save_err = ws_save_err.clone();
        let ws_save_modal_open = ws_save_modal_open.clone();
        let saving_ws_file = saving_ws_file.clone();
        let ws_tick = ws_tick.clone();
        let ws_files_tick = ws_files_tick.clone();
        let selected_ws_id = selected_ws_id.clone();
        let on_link = props.on_link_worksheet_to_file.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let raw_name = ws_save_filename.trim().to_string();
            if raw_name.is_empty() {
                ws_save_err.set(Some("Indica un nombre de archivo (ej. analisis.sql).".to_string()));
                return;
            }
            let file_name = if raw_name.to_lowercase().ends_with(".sql") {
                raw_name
            } else {
                format!("{raw_name}.sql")
            };
            let existing_ws = (*ws_save_target_id)
                .and_then(|id| ws_list.iter().find(|w| w.id == id).cloned());
            let new_ws_name = ws_save_new_ws_name.trim().to_string();
            if existing_ws.is_none() && new_ws_name.is_empty() {
                ws_save_err.set(Some("Selecciona o crea un Workspace primero.".to_string()));
                return;
            }

            let tab_id = worksheet.id.clone();
            let sql_text = worksheet.sql.clone();
            let dest_folder_opt = if existing_ws.is_some() { *ws_save_folder_id } else { None };
            let ws_save_err = ws_save_err.clone();
            let ws_save_modal_open = ws_save_modal_open.clone();
            let saving_ws_file = saving_ws_file.clone();
            let ws_tick = ws_tick.clone();
            let ws_files_tick = ws_files_tick.clone();
            let selected_ws_id = selected_ws_id.clone();
            let on_link = on_link.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                saving_ws_file.set(true);
                ws_save_err.set(None);
                let target_ws = match existing_ws {
                    Some(ws) => Ok(ws),
                    None => api::create_workspace(&new_ws_name, "").await,
                };
                match target_ws {
                    Ok(ws) => match api::create_workspace_file(
                        ws.id,
                        &file_name,
                        &sql_text,
                        dest_folder_opt,
                    )
                    .await
                    {
                        Ok(final_file) => {
                            let link = WorkspaceFileLink {
                                workspace_id: ws.id,
                                workspace_name: ws.name.clone(),
                                folder_id: final_file.folder_id,
                                file_id: final_file.id,
                                file_name: final_file.name.clone(),
                                created_at: final_file.created_at.clone(),
                                updated_at: final_file.updated_at.clone(),
                            };
                            on_link.emit((tab_id, link));
                            selected_ws_id.set(Some(ws.id));
                            ws_tick.set(ws_tick.wrapping_add(1));
                            ws_files_tick.set(ws_files_tick.wrapping_add(1));
                            ws_save_modal_open.set(false);
                            on_notify.emit(format!(
                                "Guardado como '{}' en Workspace '{}'.",
                                final_file.name, ws.name
                            ));
                        }
                        Err(err) => ws_save_err.set(Some(err)),
                    },
                    Err(err) => ws_save_err.set(Some(err)),
                }
                saving_ws_file.set(false);
            });
        })
    };

    let on_keydown = {
        let trigger_run = trigger_run.clone();
        let trigger_save = trigger_save_workspace_file.clone();
        Callback::from(move |e: KeyboardEvent| {
            if (e.ctrl_key() || e.meta_key()) && e.key() == "Enter" {
                e.prevent_default();
                trigger_run.emit(());
            } else if (e.ctrl_key() || e.meta_key()) && e.key().eq_ignore_ascii_case("s") {
                e.prevent_default();
                trigger_save.emit(());
            }
        })
    };

    let line_count = props.worksheet.sql.lines().count().max(1);
    let total_lines = if props.worksheet.sql.ends_with('\n') {
        line_count + 1
    } else {
        line_count
    };

    let numeric_col_indices: Vec<(usize, String)> = result
        .as_ref()
        .map(|res| {
            res.columns
                .iter()
                .enumerate()
                .filter(|(idx, _)| {
                    let mut saw_val = false;
                    let mut all_num = true;
                    for row in res.rows.iter().take(50) {
                        if let Some(v) = row.get(*idx) {
                            if is_json_null(v) {
                                continue;
                            }
                            saw_val = true;
                            if json_as_f64(v).is_none() || !v.is_number() {
                                all_num = false;
                                break;
                            }
                        }
                    }
                    saw_val && all_num
                })
                .map(|(i, c)| (i, c.clone()))
                .collect()
        })
        .unwrap_or_default();

    let chart_data: Vec<LabelValueItem> = result
        .as_ref()
        .map(|res| {
            if numeric_col_indices.is_empty() {
                return Vec::new();
            }
            let x_i = (*chart_x_idx).min(res.columns.len().saturating_sub(1));
            let y_i = if numeric_col_indices.iter().any(|(i, _)| *i == *chart_y_idx) {
                *chart_y_idx
            } else {
                numeric_col_indices[0].0
            };
            res.rows
                .iter()
                .take(25)
                .filter_map(|row| {
                    let lbl = row.get(x_i).map(json_cell_to_string)?;
                    let val = row.get(y_i).and_then(json_as_f64)?;
                    Some(LabelValueItem { label: lbl, value: val })
                })
                .collect()
        })
        .unwrap_or_default();

    let filter_term = tree_filter.trim().to_lowercase();
    let filtered_saved: Vec<&SavedQueryRecord> = saved_queries
        .iter()
        .filter(|q| {
            filter_term.is_empty()
                || q.name.to_lowercase().contains(&filter_term)
                || q.folder.to_lowercase().contains(&filter_term)
                || q.sql.to_lowercase().contains(&filter_term)
        })
        .collect();

    let active_ws_record: Option<WorkspaceRecord> = (*selected_ws_id)
        .and_then(|id| ws_list.iter().find(|w| w.id == id).cloned());

    let toggle_ws_folder = {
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

    let open_ws_file_cb = {
        let on_open = props.on_open_workspace_file.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |(ws_rec, fid): (WorkspaceRecord, i64)| {
            let wsid = ws_rec.id;
            let on_open = on_open.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                match api::get_workspace_file(wsid, fid).await {
                    Ok(full) => on_open.emit((ws_rec, full)),
                    Err(err) => on_notify.emit(format!("Error al abrir archivo: {err}")),
                }
            });
        })
    };

    let dup_ws_file_cb = {
        let ws_files_tick = ws_files_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |(wsid, fid): (i64, i64)| {
            let ws_files_tick = ws_files_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                match api::duplicate_workspace_file(wsid, fid, None).await {
                    Ok(copy) => {
                        ws_files_tick.set(ws_files_tick.wrapping_add(1));
                        on_notify.emit(format!("Copia '{}' creada.", copy.name));
                    }
                    Err(err) => on_notify.emit(format!("Error al duplicar: {err}")),
                }
            });
        })
    };

    let ws_is_undeployed = (*ws_err)
        .as_deref()
        .map(api::is_workspaces_undeployed_err)
        .unwrap_or(false);

    html! {
        <div class="sql-ide">
            { if *browser_open {
                html! {
                    <aside class="object-browser">
                        <div class="panel-header">
                            <div class="segmented" style="height: 26px;">
                                <button
                                    class={if *browser_tab == "objects" { "seg-btn active" } else { "seg-btn" }}
                                    style="height: 20px; padding: 0 6px; font-size: 10.5px;"
                                    onclick={{
                                        let bt = browser_tab.clone();
                                        Callback::from(move |_| bt.set("objects"))
                                    }}
                                >
                                    { "Objetos" }
                                </button>
                                <button
                                    class={if *browser_tab == "workspaces" { "seg-btn active" } else { "seg-btn" }}
                                    style="height: 20px; padding: 0 6px; font-size: 10.5px;"
                                    onclick={{
                                        let bt = browser_tab.clone();
                                        Callback::from(move |_| bt.set("workspaces"))
                                    }}
                                >
                                    { "Workspaces" }
                                </button>
                                <button
                                    class={if *browser_tab == "saved" { "seg-btn active" } else { "seg-btn" }}
                                    style="height: 20px; padding: 0 6px; font-size: 10.5px;"
                                    onclick={{
                                        let bt = browser_tab.clone();
                                        Callback::from(move |_| bt.set("saved"))
                                    }}
                                >
                                    { format!("Fav ({})", saved_queries.len()) }
                                </button>
                            </div>
                            <div class="row" style="gap: 2px;">
                                <button
                                    class="icon-btn icon-btn-sm"
                                    title="Actualizar"
                                    onclick={{
                                        let on_refresh_db = props.on_refresh_db.clone();
                                        let saved_tick = saved_tick.clone();
                                        let ws_tick = ws_tick.clone();
                                        let ws_files_tick = ws_files_tick.clone();
                                        Callback::from(move |_| {
                                            on_refresh_db.emit(());
                                            saved_tick.set(*saved_tick + 1);
                                            ws_tick.set(ws_tick.wrapping_add(1));
                                            ws_files_tick.set(ws_files_tick.wrapping_add(1));
                                        })
                                    }}
                                >
                                    { icon_refresh(13) }
                                </button>
                                <button
                                    class="icon-btn icon-btn-sm"
                                    title="Ocultar panel lateral"
                                    onclick={{
                                        let browser_open = browser_open.clone();
                                        Callback::from(move |_| browser_open.set(false))
                                    }}
                                >
                                    { icon_panel_left(13) }
                                </button>
                            </div>
                        </div>

                        <div class="tree-search">
                            <div class="search-wrap">
                                <span class="search-icon">{ icon_search(12) }</span>
                                <input
                                    class="input input-sm"
                                    type="text"
                                    placeholder={match *browser_tab {
                                        "workspaces" => "Filtrar archivos .sql…",
                                        "saved" => "Buscar guardadas…",
                                        _ => "Filtrar tablas…",
                                    }}
                                    value={(*tree_filter).clone()}
                                    oninput={{
                                        let tree_filter = tree_filter.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                tree_filter.set(el.value());
                                            }
                                        })
                                    }}
                                />
                            </div>
                        </div>

                        { if *browser_tab == "workspaces" {
                            html! {
                                <div class="tree-scroll" style="padding: 8px;">
                                    { if let Some(err) = (*ws_err).as_ref() {
                                        html! {
                                            <div class={if ws_is_undeployed { "alert alert-warn" } else { "alert alert-err" }} style="font-size: 11px; flex-direction: column; gap: 6px;">
                                                <div style="font-weight: 600;">
                                                    { if ws_is_undeployed {
                                                        "Workspaces pendiente en Render"
                                                    } else {
                                                        "Error al cargar Workspaces"
                                                    } }
                                                </div>
                                                <div>{ api::format_api_error(err) }</div>
                                                <button
                                                    class="btn btn-sm"
                                                    onclick={{
                                                        let ws_tick = ws_tick.clone();
                                                        Callback::from(move |_| ws_tick.set(ws_tick.wrapping_add(1)))
                                                    }}
                                                >
                                                    { icon_refresh(11) }
                                                    <span>{ "Reintentar" }</span>
                                                </button>
                                            </div>
                                        }
                                    } else if *ws_loading && ws_list.is_empty() {
                                        html! { <div class="muted" style="padding: 8px; font-size: 11.5px;">{ "Cargando Workspaces…" }</div> }
                                    } else if ws_list.is_empty() {
                                        html! {
                                            <div class="empty-state" style="padding: 20px 10px;">
                                                { icon_folder(18) }
                                                <div class="empty-state-title" style="font-size: 12px;">{ "Sin Workspaces aún" }</div>
                                                <div class="empty-state-desc" style="font-size: 11px;">
                                                    { "Crea uno en la vista Workspaces o guarda esta pestaña con Guardar .sql." }
                                                </div>
                                                <button
                                                    class="btn btn-sm btn-primary"
                                                    onclick={props.on_navigate_workspaces.reform(|_| ())}
                                                >
                                                    { icon_plus(11) }
                                                    <span>{ "Ir a Workspaces" }</span>
                                                </button>
                                            </div>
                                        }
                                    } else {
                                        html! {
                                            <div class="stack" style="gap: 8px;">
                                                <div class="row" style="gap: 4px;">
                                                    <select
                                                        class="select select-sm"
                                                        style="flex: 1; min-width: 0;"
                                                        value={selected_ws_id.map(|id| id.to_string()).unwrap_or_default()}
                                                        onchange={{
                                                            let selected_ws_id = selected_ws_id.clone();
                                                            Callback::from(move |e: Event| {
                                                                if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                                    if let Ok(id) = el.value().parse::<i64>() {
                                                                        selected_ws_id.set(Some(id));
                                                                    }
                                                                }
                                                            })
                                                        }}
                                                    >
                                                        { for ws_list.iter().map(|w| {
                                                            html! { <option value={w.id.to_string()}>{ &w.name }</option> }
                                                        }) }
                                                    </select>
                                                    <button
                                                        class="icon-btn icon-btn-sm"
                                                        title="Administrar Workspaces"
                                                        onclick={props.on_navigate_workspaces.reform(|_| ())}
                                                    >
                                                        { icon_folder(13) }
                                                    </button>
                                                </div>

                                                { if let Some(ferr) = (*ws_files_err).as_ref() {
                                                    html! { <div class="alert alert-err" style="font-size: 11px;">{ ferr }</div> }
                                                } else if *ws_files_loading && ws_files.is_empty() {
                                                    html! { <div class="muted" style="font-size: 11.5px;">{ "Cargando archivos…" }</div> }
                                                } else if let Some(ws_rec) = active_ws_record.as_ref() {
                                                    if ws_files.is_empty() && ws_folders.is_empty() {
                                                        html! {
                                                            <div class="empty-state" style="padding: 18px 8px;">
                                                                { icon_worksheet(16) }
                                                                <div class="empty-state-title" style="font-size: 11.5px;">{ "Workspace vacío" }</div>
                                                                <div class="empty-state-desc" style="font-size: 10.5px;">
                                                                    { "Usa Guardar en Workspace arriba o crea carpetas desde la vista Workspaces." }
                                                                </div>
                                                            </div>
                                                        }
                                                    } else {
                                                        let ctx = WsTreeRenderCtx {
                                                            ws: ws_rec,
                                                            folders: &ws_folders,
                                                            files: &ws_files,
                                                            open_folders: &open_ws_folders,
                                                            filter_term: &filter_term,
                                                            active_link: props.worksheet.workspace_link.as_ref(),
                                                            on_toggle_folder: &toggle_ws_folder,
                                                            on_open_file: &open_ws_file_cb,
                                                            on_dup_file: &dup_ws_file_cb,
                                                        };
                                                        html! {
                                                            <div class="stack" style="gap: 2px;">
                                                                { render_ws_branch(&ctx, None, 0) }
                                                            </div>
                                                        }
                                                    }
                                                } else { html! {} } }
                                            </div>
                                        }
                                    } }
                                </div>
                            }
                        } else if *browser_tab == "saved" {
                            html! {
                                <div class="tree-scroll" style="padding: 0;">
                                    { if let Some(err) = (*saved_err).as_ref() {
                                        html! {
                                            <div style="padding: 10px;">
                                                <div class="alert alert-err" style="font-size: 11px;">{ err }</div>
                                            </div>
                                        }
                                    } else if *saved_loading && saved_queries.is_empty() {
                                        html! { <div class="muted" style="padding: 12px; font-size: 11.5px;">{ "Cargando consultas…" }</div> }
                                    } else if filtered_saved.is_empty() {
                                        html! {
                                            <div class="empty-state" style="padding: 24px 12px;">
                                                { icon_bookmark(18) }
                                                <div class="empty-state-title" style="font-size: 12px;">{ "Sin consultas guardadas" }</div>
                                                <div class="empty-state-desc" style="font-size: 11px;">
                                                    { "Usa el botón Guardar en la barra del editor para persistir tus consultas favoritas en SQLite." }
                                                </div>
                                            </div>
                                        }
                                    } else {
                                        html! {
                                            <>
                                                { for filtered_saved.into_iter().map(|q| {
                                                    let load_sql = q.sql.clone();
                                                    let load_name = q.name.clone();
                                                    let on_change = props.on_change_sql.clone();
                                                    let on_notify = props.on_notify.clone();
                                                    let load_cb = Callback::from(move |_| {
                                                        on_change.emit(load_sql.clone());
                                                        on_notify.emit(format!("Cargada '{load_name}' en el editor."));
                                                    });

                                                    let edit_cb = {
                                                        let editing_saved_id = editing_saved_id.clone();
                                                        let save_name = save_name.clone();
                                                        let save_folder = save_folder.clone();
                                                        let save_desc = save_desc.clone();
                                                        let save_form_err = save_form_err.clone();
                                                        let save_modal_open = save_modal_open.clone();
                                                        let on_change = props.on_change_sql.clone();
                                                        let q_clone = q.clone();
                                                        Callback::from(move |e: MouseEvent| {
                                                            e.stop_propagation();
                                                            on_change.emit(q_clone.sql.clone());
                                                            editing_saved_id.set(Some(q_clone.id));
                                                            save_name.set(q_clone.name.clone());
                                                            save_folder.set(q_clone.folder.clone());
                                                            save_desc.set(q_clone.description.clone());
                                                            save_form_err.set(None);
                                                            save_modal_open.set(true);
                                                        })
                                                    };

                                                    let qid = q.id;
                                                    let del_cb = {
                                                        let saved_tick = saved_tick.clone();
                                                        let on_notify = props.on_notify.clone();
                                                        Callback::from(move |e: MouseEvent| {
                                                            e.stop_propagation();
                                                            let saved_tick = saved_tick.clone();
                                                            let on_notify = on_notify.clone();
                                                            spawn_local(async move {
                                                                match api::delete_saved_query(qid).await {
                                                                    Ok(_) => {
                                                                        saved_tick.set(*saved_tick + 1);
                                                                        on_notify.emit("Consulta eliminada.".to_string());
                                                                    }
                                                                    Err(err) => on_notify.emit(format!("Error al eliminar: {err}")),
                                                                }
                                                            });
                                                        })
                                                    };

                                                    html! {
                                                        <div class="saved-query-item" onclick={load_cb} title="Click para cargar SQL en el editor">
                                                            <div class="row-between" style="gap: 4px;">
                                                                <span class="truncate" style="font-weight: 600; font-size: 12px; color: var(--text);">
                                                                    { &q.name }
                                                                </span>
                                                                <div class="row" style="gap: 2px; flex-shrink: 0;">
                                                                    <button class="icon-btn icon-btn-sm" title="Editar consulta guardada" onclick={edit_cb}>
                                                                        { icon_edit(11) }
                                                                    </button>
                                                                    <button class="icon-btn icon-btn-sm" title="Eliminar" onclick={del_cb}>
                                                                        { icon_close(11) }
                                                                    </button>
                                                                </div>
                                                            </div>
                                                            <div class="row" style="gap: 6px;">
                                                                <span class="badge" style="padding: 0 5px; font-size: 9.5px;">{ &q.folder }</span>
                                                                { if !q.description.is_empty() {
                                                                    html! { <span class="muted truncate" style="font-size: 10.5px;">{ &q.description }</span> }
                                                                } else { html! {} } }
                                                            </div>
                                                            <div class="mono muted truncate" style="font-size: 10.5px;">{ &q.sql }</div>
                                                        </div>
                                                    }
                                                }) }
                                            </>
                                        }
                                    } }
                                </div>
                            }
                        } else {
                            html! {
                                <div class="tree-scroll">
                                    { for ["bronze", "silver", "gold"].iter().map(|schema| {
                                        let sc = (*schema).to_string();
                                        let tables: Vec<String> = props
                                            .db_tree
                                            .as_ref()
                                            .map(|t| {
                                                t.tables_for(schema)
                                                    .iter()
                                                    .filter(|name| {
                                                        filter_term.is_empty()
                                                            || name.to_lowercase().contains(&filter_term)
                                                            || schema.contains(&filter_term)
                                                    })
                                                    .cloned()
                                                    .collect()
                                            })
                                            .unwrap_or_default();
                                        let is_open = open_schemas.contains(&sc) || !filter_term.is_empty();
                                        let toggle_sc = {
                                            let open_schemas = open_schemas.clone();
                                            let sc_c = sc.clone();
                                            Callback::from(move |_| {
                                                let mut next = (*open_schemas).clone();
                                                if next.contains(&sc_c) {
                                                    next.remove(&sc_c);
                                                } else {
                                                    next.insert(sc_c.clone());
                                                }
                                                open_schemas.set(next);
                                            })
                                        };

                                        html! {
                                            <div style="margin-bottom: 4px;">
                                                <button class="tree-row" onclick={toggle_sc}>
                                                    <span class="muted">{ if is_open { icon_chevron_down(12) } else { icon_chevron_right(12) } }</span>
                                                    <span class={format!("layer-dot {schema}")} />
                                                    <span style="font-weight: 600; font-size: 11.5px; text-transform: uppercase; letter-spacing: 0.04em; flex: 1;">
                                                        { *schema }
                                                    </span>
                                                    <span class="muted tabular" style="font-size: 10.5px;">{ tables.len() }</span>
                                                </button>

                                                { if is_open {
                                                    if tables.is_empty() {
                                                        html! {
                                                            <div class="muted" style="padding: 3px 10px 4px 28px; font-size: 11px;">
                                                                { "Sin tablas" }
                                                            </div>
                                                        }
                                                    } else {
                                                        html! {
                                                            <>
                                                                { for tables.into_iter().map(|tbl| {
                                                                    let key = format!("{schema}.{tbl}");
                                                                    let is_exp = expanded_tables.contains(&key);
                                                                    let cached = table_cache.get(&key).cloned();

                                                                    let toggle_tbl = {
                                                                        let expanded_tables = expanded_tables.clone();
                                                                        let table_cache = table_cache.clone();
                                                                        let key_c = key.clone();
                                                                        let sc_c = (*schema).to_string();
                                                                        let tbl_c = tbl.clone();
                                                                        Callback::from(move |_| {
                                                                            let mut next = (*expanded_tables).clone();
                                                                            if next.contains(&key_c) {
                                                                                next.remove(&key_c);
                                                                            } else {
                                                                                next.insert(key_c.clone());
                                                                                if !table_cache.contains_key(&key_c) {
                                                                                    let tc = table_cache.clone();
                                                                                    let kc = key_c.clone();
                                                                                    let sc2 = sc_c.clone();
                                                                                    let tb2 = tbl_c.clone();
                                                                                    spawn_local(async move {
                                                                                        if let Ok(detail) = api::get_table_details(&sc2, &tb2).await {
                                                                                            let mut map = (*tc).clone();
                                                                                            map.insert(kc, detail);
                                                                                            tc.set(map);
                                                                                        }
                                                                                    });
                                                                                }
                                                                            }
                                                                            expanded_tables.set(next);
                                                                        })
                                                                    };

                                                                    let load_select = {
                                                                        let on_change = props.on_change_sql.clone();
                                                                        let t = tbl.clone();
                                                                        Callback::from(move |e: MouseEvent| {
                                                                            e.stop_propagation();
                                                                            on_change.emit(format!("SELECT *\nFROM \"{t}\"\nLIMIT 100;"));
                                                                        })
                                                                    };

                                                                    let open_db = {
                                                                        let on_open = props.on_open_table.clone();
                                                                        let sc_c = (*schema).to_string();
                                                                        let t = tbl.clone();
                                                                        Callback::from(move |e: MouseEvent| {
                                                                            e.stop_propagation();
                                                                            on_open.emit((sc_c.clone(), t.clone()));
                                                                        })
                                                                    };

                                                                    html! {
                                                                        <div>
                                                                            <div class="tree-row" style="padding-left: 16px;" onclick={toggle_tbl}>
                                                                                <span class="muted">{ if is_exp { icon_chevron_down(11) } else { icon_chevron_right(11) } }</span>
                                                                                <span style="color: var(--brand); display: flex;">{ icon_table(12) }</span>
                                                                                <span class="mono truncate" style="font-size: 11.5px; flex: 1;" title={tbl.clone()}>{ &tbl }</span>
                                                                                <span class="tree-row-actions">
                                                                                    <button
                                                                                        class="icon-btn icon-btn-sm"
                                                                                        title="Insertar SELECT * LIMIT 100"
                                                                                        onclick={load_select}
                                                                                    >
                                                                                        { icon_play(10) }
                                                                                    </button>
                                                                                    <button
                                                                                        class="icon-btn icon-btn-sm"
                                                                                        title="Inspeccionar en Databases"
                                                                                        onclick={open_db}
                                                                                    >
                                                                                        { icon_database(11) }
                                                                                    </button>
                                                                                </span>
                                                                            </div>

                                                                            { if is_exp {
                                                                                if let Some(detail) = cached {
                                                                                    html! {
                                                                                        <div style="margin-bottom: 4px;">
                                                                                            { for detail.columns.iter().map(|col| {
                                                                                                let col_name = col.name.clone();
                                                                                                let cur_sql = props.worksheet.sql.clone();
                                                                                                let on_change = props.on_change_sql.clone();
                                                                                                let on_notify = props.on_notify.clone();
                                                                                                let insert_cb = Callback::from(move |_| {
                                                                                                    let sep = if cur_sql.is_empty() || cur_sql.ends_with(' ') || cur_sql.ends_with('\n') { "" } else { " " };
                                                                                                    on_change.emit(format!("{cur_sql}{sep}\"{col_name}\""));
                                                                                                    on_notify.emit(format!("Columna \"{col_name}\" insertada."));
                                                                                                });
                                                                                                html! {
                                                                                                    <button
                                                                                                        class="tree-col-row"
                                                                                                        onclick={insert_cb}
                                                                                                        title="Click para insertar nombre de columna"
                                                                                                    >
                                                                                                        <span class="mono truncate">{ &col.name }</span>
                                                                                                        <span class="tree-col-type">{ &col.col_type }</span>
                                                                                                    </button>
                                                                                                }
                                                                                            }) }
                                                                                        </div>
                                                                                    }
                                                                                } else {
                                                                                    html! {
                                                                                        <div class="muted" style="padding: 2px 10px 4px 38px; font-size: 10.5px;">
                                                                                            { "Cargando columnas…" }
                                                                                        </div>
                                                                                    }
                                                                                }
                                                                            } else { html! {} } }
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
                                </div>
                            }
                        } }
                    </aside>
                }
            } else { html! {} } }

            <section class="sql-main">
                <div class="sql-toolbar">
                    <div class="row" style="gap: 8px; min-width: 0;">
                        { if !*browser_open {
                            html! {
                                <button
                                    class="btn btn-sm"
                                    title="Mostrar panel lateral"
                                    onclick={{
                                        let browser_open = browser_open.clone();
                                        let on_close_global_panel = props.on_close_global_panel.clone();
                                        Callback::from(move |_| {
                                            on_close_global_panel.emit(());
                                            browser_open.set(true);
                                        })
                                    }}
                                >
                                    { icon_panel_left(13) }
                                    <span>{ "Objetos" }</span>
                                </button>
                            }
                        } else { html! {} } }
                        <span class="badge mono" style="font-size: 11px;">
                            { icon_database(11) }
                            <span>{ "teinor.db" }</span>
                        </span>
                        <span class="badge badge-brand" style="font-size: 10.5px;">
                            { "Solo lectura · SELECT / WITH" }
                        </span>
                        { if let Some(link) = props.worksheet.workspace_link.as_ref() {
                            let loc = if link.folder_id.is_some() && !ws_folders.is_empty() && *selected_ws_id == Some(link.workspace_id) {
                                format!("{} / {} / {}", link.workspace_name, folder_path_label(&ws_folders, link.folder_id), link.file_name)
                            } else {
                                format!("{} / {}", link.workspace_name, link.file_name)
                            };
                            html! {
                                <span
                                    class="badge badge-ok truncate"
                                    style="font-size: 10.5px; max-width: 280px;"
                                    title={format!("Creado: {} · Modificado: {}", link.created_at, link.updated_at)}
                                >
                                    { icon_folder(11) }
                                    <span class="truncate">{ loc }</span>
                                </span>
                            }
                        } else { html! {} } }
                    </div>

                    <div class="row" style="gap: 6px; flex-shrink: 0;">
                        <select
                            class="select select-sm mono"
                            title="Límite máximo de filas"
                            value={row_limit.to_string()}
                            onchange={{
                                let row_limit = row_limit.clone();
                                Callback::from(move |e: Event| {
                                    if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                        if let Ok(n) = el.value().parse::<usize>() {
                                            row_limit.set(n);
                                        }
                                    }
                                })
                            }}
                        >
                            <option value="100">{ "Límite 100" }</option>
                            <option value="500">{ "Límite 500" }</option>
                            <option value="1000">{ "Límite 1,000" }</option>
                            <option value="5000">{ "Límite 5,000" }</option>
                        </select>

                        <button
                            class="btn btn-sm"
                            disabled={*saving_ws_file}
                            onclick={trigger_save_workspace_file.reform(|_| ())}
                            title={if props.worksheet.workspace_link.is_some() {
                                "Guardar cambios sobre el archivo original con control de revisión (Ctrl+S)"
                            } else {
                                "Guardar esta consulta como archivo .sql en un Workspace (Ctrl+S)"
                            }}
                        >
                            { icon_save(12) }
                            <span>
                                { if *saving_ws_file {
                                    "Guardando…"
                                } else if props.worksheet.workspace_link.is_some() {
                                    "Guardar .sql"
                                } else {
                                    "Guardar en Workspace"
                                } }
                            </span>
                        </button>

                        { if props.worksheet.workspace_link.is_some() {
                            html! {
                                <button
                                    class="btn btn-sm"
                                    disabled={*saving_ws_file}
                                    onclick={open_save_as_workspace.reform(|_| ())}
                                    title="Guardar como un archivo SQL nuevo en cualquier carpeta"
                                >
                                    { icon_copy(12) }
                                    <span>{ "Guardar como" }</span>
                                </button>
                            }
                        } else { html! {} } }

                        <button
                            class="btn btn-sm"
                            onclick={open_save_new}
                            title="Guardar en Consultas Favoritas (/api/saved-queries)"
                        >
                            { icon_bookmark(12) }
                            <span>{ "Favorita" }</span>
                        </button>

                        <button
                            class="btn btn-sm"
                            disabled={*explaining}
                            onclick={trigger_explain.reform(|_| ())}
                            title="Inspeccionar EXPLAIN QUERY PLAN en SQLite"
                        >
                            { icon_layers(12) }
                            <span>{ if *explaining { "Analizando…" } else { "Plan" } }</span>
                        </button>

                        <button
                            class="icon-btn"
                            title="Copiar SQL"
                            onclick={{
                                let sql = props.worksheet.sql.clone();
                                let on_notify = props.on_notify.clone();
                                Callback::from(move |_| {
                                    copy_text_to_clipboard(&sql);
                                    on_notify.emit("SQL copiado al portapapeles.".to_string());
                                })
                            }}
                        >
                            { icon_copy(14) }
                        </button>

                        <button
                            class="icon-btn"
                            title="Limpiar editor"
                            onclick={{
                                let on_change = props.on_change_sql.clone();
                                Callback::from(move |_| on_change.emit(String::new()))
                            }}
                        >
                            { icon_trash(14) }
                        </button>

                        <button
                            class="btn btn-primary"
                            disabled={*running}
                            onclick={trigger_run.reform(|_| ())}
                            title="Ejecutar consulta (Ctrl+Enter)"
                        >
                            { icon_play(11) }
                            <span>{ if *running { "Ejecutando…" } else { "Ejecutar" } }</span>
                        </button>
                    </div>
                </div>

                <div class="sql-editor-pane">
                    <div class="sql-gutter" aria-hidden="true">
                        { for (1..=total_lines).map(|n| html! { <div>{ n }</div> }) }
                    </div>
                    <textarea
                        class="sql-input"
                        spellcheck="false"
                        placeholder="Escribe una consulta SQL de solo lectura (SELECT o WITH)… Presiona Ctrl+Enter para ejecutar."
                        value={props.worksheet.sql.clone()}
                        oninput={{
                            let on_change = props.on_change_sql.clone();
                            Callback::from(move |e: InputEvent| {
                                if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() {
                                    on_change.emit(el.value());
                                }
                            })
                        }}
                        onkeydown={on_keydown}
                    />
                </div>

                <div class="sql-results-pane">
                    <div class="results-header">
                        <div class="row" style="gap: 10px;">
                            <div class="segmented">
                                <button
                                    class={if *result_tab == "table" { "seg-btn active" } else { "seg-btn" }}
                                    onclick={{
                                        let result_tab = result_tab.clone();
                                        Callback::from(move |_| result_tab.set("table"))
                                    }}
                                >
                                    { icon_table(12) }
                                    <span>{ "Resultados" }</span>
                                </button>
                                <button
                                    class={if *result_tab == "chart" { "seg-btn active" } else { "seg-btn" }}
                                    disabled={result.is_none()}
                                    onclick={{
                                        let result_tab = result_tab.clone();
                                        Callback::from(move |_| result_tab.set("chart"))
                                    }}
                                >
                                    { icon_chart_bar(12) }
                                    <span>{ "Gráfico" }</span>
                                </button>
                                <button
                                    class={if *result_tab == "profile" { "seg-btn active" } else { "seg-btn" }}
                                    disabled={profile.is_none()}
                                    onclick={{
                                        let result_tab = result_tab.clone();
                                        Callback::from(move |_| result_tab.set("profile"))
                                    }}
                                >
                                    { icon_layers(12) }
                                    <span>{ "Query Profile" }</span>
                                </button>
                            </div>

                            { if let Some(res) = (*result).as_ref() {
                                html! {
                                    <div class="row" style="gap: 8px; font-size: 11.5px;">
                                        <span class="badge badge-ok">
                                            <span class="status-dot ok" style="box-shadow: none;" />
                                            <span>{ "Success" }</span>
                                        </span>
                                        <span class="muted tabular">{ format!("{} filas", format_int_commas(res.row_count as i64)) }</span>
                                        <span class="muted tabular">{ format!("{:.2} ms", res.duration_ms) }</span>
                                        <span class="muted mono">{ format!("#{}", res.id) }</span>
                                    </div>
                                }
                            } else if error.is_some() {
                                html! {
                                    <span class="badge badge-err">
                                        <span class="status-dot err" style="box-shadow: none;" />
                                        <span>{ "Error SQL" }</span>
                                    </span>
                                }
                            } else { html! {} } }
                        </div>

                        <span class="muted" style="font-size: 11px;">{ "Atajo: Ctrl + Enter" }</span>
                    </div>

                    { if let Some(err) = (*error).as_ref() {
                        html! {
                            <div style="padding: 16px;">
                                <div class="alert alert-err">
                                    { icon_alert(15) }
                                    <div style="min-width: 0;">
                                        <div style="font-weight: 600; margin-bottom: 2px;">{ "No se pudo ejecutar la consulta" }</div>
                                        <div class="mono" style="font-size: 11.5px; word-break: break-word;">{ err }</div>
                                    </div>
                                </div>
                            </div>
                        }
                    } else if *result_tab == "profile" {
                        if let Some(exp) = (*profile).as_ref() {
                            html! {
                                <div style="flex: 1; overflow-y: auto; padding: 14px 16px; display: flex; flex-direction: column; gap: 10px;">
                                    <div class="row-between">
                                        <span style="font-weight: 600; font-size: 12.5px;">{ "Plan de ejecución real (EXPLAIN QUERY PLAN)" }</span>
                                        <span class="badge tabular">{ format!("{} pasos", exp.steps.len()) }</span>
                                    </div>
                                    <div class="stack" style="gap: 8px;">
                                        { for exp.steps.iter().map(|s| html! {
                                            <div class="explain-step mono">
                                                <span class="badge badge-brand tabular">{ format!("Paso {}", s.id) }</span>
                                                <span style="color: var(--text); word-break: break-word;">{ &s.detail }</span>
                                            </div>
                                        }) }
                                    </div>
                                </div>
                            }
                        } else {
                            html! {
                                <div class="results-empty">
                                    { icon_layers(20) }
                                    <div class="empty-state-title">{ "Sin Query Profile cargado" }</div>
                                    <div class="empty-state-desc">{ "Ejecuta una consulta o pulsa Plan para ver los pasos de SQLite." }</div>
                                </div>
                            }
                        }
                    } else if let Some(res) = (*result).as_ref() {
                        if *result_tab == "chart" {
                            html! {
                                <div style="flex: 1; overflow-y: auto; padding: 14px 16px; display: flex; flex-direction: column; gap: 12px;">
                                    { if numeric_col_indices.is_empty() {
                                        html! {
                                            <div class="empty-state">
                                                { icon_chart_bar(22) }
                                                <div class="empty-state-title">{ "Sin columnas numéricas" }</div>
                                                <div class="empty-state-desc">
                                                    { "Incluye al menos una columna numérica en tu SELECT para visualizar los resultados como gráfico." }
                                                </div>
                                            </div>
                                        }
                                    } else {
                                        html! {
                                            <>
                                                <div class="row-wrap" style="gap: 10px;">
                                                    <div class="row" style="gap: 6px;">
                                                        <span class="muted" style="font-size: 11.5px; font-weight: 600;">{ "Eje X:" }</span>
                                                        <select
                                                            class="select select-sm mono"
                                                            value={chart_x_idx.to_string()}
                                                            onchange={{
                                                                let chart_x_idx = chart_x_idx.clone();
                                                                Callback::from(move |e: Event| {
                                                                    if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                                        if let Ok(i) = el.value().parse::<usize>() {
                                                                            chart_x_idx.set(i);
                                                                        }
                                                                    }
                                                                })
                                                            }}
                                                        >
                                                            { for res.columns.iter().enumerate().map(|(i, c)| {
                                                                html! { <option value={i.to_string()}>{ c }</option> }
                                                            }) }
                                                        </select>
                                                    </div>

                                                    <div class="row" style="gap: 6px;">
                                                        <span class="muted" style="font-size: 11.5px; font-weight: 600;">{ "Valor Y:" }</span>
                                                        <select
                                                            class="select select-sm mono"
                                                            value={chart_y_idx.to_string()}
                                                            onchange={{
                                                                let chart_y_idx = chart_y_idx.clone();
                                                                Callback::from(move |e: Event| {
                                                                    if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                                        if let Ok(i) = el.value().parse::<usize>() {
                                                                            chart_y_idx.set(i);
                                                                        }
                                                                    }
                                                                })
                                                            }}
                                                        >
                                                            { for numeric_col_indices.iter().map(|(i, c)| {
                                                                html! { <option value={i.to_string()}>{ c }</option> }
                                                            }) }
                                                        </select>
                                                    </div>

                                                    <div class="segmented">
                                                        <button
                                                            class={if *chart_kind == ChartKind::Bar { "seg-btn active" } else { "seg-btn" }}
                                                            onclick={{
                                                                let ck = chart_kind.clone();
                                                                Callback::from(move |_| ck.set(ChartKind::Bar))
                                                            }}
                                                        >
                                                            { icon_chart_bar(12) }
                                                            <span>{ "Barras" }</span>
                                                        </button>
                                                        <button
                                                            class={if *chart_kind == ChartKind::Line { "seg-btn active" } else { "seg-btn" }}
                                                            onclick={{
                                                                let ck = chart_kind.clone();
                                                                Callback::from(move |_| ck.set(ChartKind::Line))
                                                            }}
                                                        >
                                                            { icon_chart_line(12) }
                                                            <span>{ "Línea" }</span>
                                                        </button>
                                                    </div>
                                                </div>

                                                <div class="card">
                                                    <div class="card-body">
                                                        <SvgChart
                                                            title="Resultado SQL"
                                                            data={chart_data}
                                                            kind={*chart_kind}
                                                            bare={true}
                                                        />
                                                    </div>
                                                </div>
                                            </>
                                        }
                                    } }
                                </div>
                            }
                        } else {
                            let export_name = format!("query_{}.csv", res.id);
                            html! {
                                <DataGrid
                                    columns={res.columns.clone()}
                                    rows={res.rows.clone()}
                                    export_filename={export_name}
                                    empty_message="La consulta se ejecutó correctamente pero no devolvió filas."
                                    on_notify={Some(props.on_notify.clone())}
                                />
                            }
                        }
                    } else {
                        html! {
                            <div class="results-empty">
                                { icon_table(22) }
                                <div class="empty-state-title">{ "Listo para consultar" }</div>
                                <div class="empty-state-desc">
                                    { "Escribe un SELECT o WITH arriba y presiona Ejecutar (Ctrl+Enter). Las tablas y consultas guardadas están en el panel izquierdo." }
                                </div>
                            </div>
                        }
                    } }
                </div>
            </section>

            { if *save_modal_open {
                let is_edit = editing_saved_id.is_some();
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let open = save_modal_open.clone();
                            Callback::from(move |_| open.set(false))
                        }}
                    >
                        <form
                            class="modal-card"
                            onsubmit={on_save_submit}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_bookmark(15) }
                                    <span>{ if is_edit { "Editar consulta guardada" } else { "Guardar consulta en SQLite" } }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let open = save_modal_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*save_form_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div class="row-wrap" style="gap: 10px;">
                                <div style="flex: 1.4; min-width: 180px;">
                                    <label class="field-label">{ "Nombre" }</label>
                                    <input
                                        class="input input-full"
                                        type="text"
                                        required=true
                                        placeholder="Ej. Ventas por categoría"
                                        value={(*save_name).clone()}
                                        oninput={{
                                            let s = save_name.clone();
                                            Callback::from(move |e: InputEvent| {
                                                if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                    s.set(el.value());
                                                }
                                            })
                                        }}
                                    />
                                </div>
                                <div style="flex: 1; min-width: 130px;">
                                    <label class="field-label">{ "Carpeta" }</label>
                                    <input
                                        class="input input-full"
                                        type="text"
                                        placeholder="General"
                                        value={(*save_folder).clone()}
                                        oninput={{
                                            let s = save_folder.clone();
                                            Callback::from(move |e: InputEvent| {
                                                if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                    s.set(el.value());
                                                }
                                            })
                                        }}
                                    />
                                </div>
                            </div>

                            <div>
                                <label class="field-label">{ "Descripción (opcional)" }</label>
                                <textarea
                                    class="textarea"
                                    rows="2"
                                    placeholder="Breve nota sobre qué analiza esta consulta…"
                                    value={(*save_desc).clone()}
                                    oninput={{
                                        let s = save_desc.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() {
                                                s.set(el.value());
                                            }
                                        })
                                    }}
                                />
                            </div>

                            <div>
                                <span class="field-label">{ "SQL que se guardará" }</span>
                                <pre class="code-block" style="max-height: 120px; overflow-y: auto;">{ &props.worksheet.sql }</pre>
                            </div>

                            <div class="row" style="justify-content: flex-end;">
                                <button
                                    type="button"
                                    class="btn"
                                    onclick={{
                                        let open = save_modal_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*saving_query}>
                                    { if *saving_query { "Guardando…" } else if is_edit { "Actualizar" } else { "Guardar" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }

            { if *ws_save_modal_open {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let open = ws_save_modal_open.clone();
                            Callback::from(move |_| open.set(false))
                        }}
                    >
                        <form
                            class="modal-card"
                            onsubmit={on_ws_save_submit}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_folder(15) }
                                    <span>{ "Guardar como archivo SQL en Workspace" }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let open = ws_save_modal_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*ws_save_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            { if ws_list.is_empty() {
                                html! {
                                    <div>
                                        <label class="field-label">{ "Nombre del nuevo Workspace" }</label>
                                        <input
                                            class="input input-full"
                                            type="text"
                                            required=true
                                            placeholder="My Workspace"
                                            value={(*ws_save_new_ws_name).clone()}
                                            oninput={{
                                                let s = ws_save_new_ws_name.clone();
                                                Callback::from(move |e: InputEvent| {
                                                    if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                        s.set(el.value());
                                                    }
                                                })
                                            }}
                                        />
                                    </div>
                                }
                            } else {
                                let save_flat_folders = flatten_folder_tree(&ws_save_folders);
                                html! {
                                    <div class="stack" style="gap: 10px;">
                                        <div>
                                            <label class="field-label">{ "Workspace destino" }</label>
                                            <select
                                                class="select input-full"
                                                value={ws_save_target_id.map(|id| id.to_string()).unwrap_or_default()}
                                                onchange={{
                                                    let target = ws_save_target_id.clone();
                                                    let f_target = ws_save_folder_id.clone();
                                                    Callback::from(move |e: Event| {
                                                        if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                            if let Ok(id) = el.value().parse::<i64>() {
                                                                target.set(Some(id));
                                                                f_target.set(None);
                                                            }
                                                        }
                                                    })
                                                }}
                                            >
                                                { for ws_list.iter().map(|w| {
                                                    html! { <option value={w.id.to_string()}>{ &w.name }</option> }
                                                }) }
                                            </select>
                                        </div>

                                        <div>
                                            <label class="field-label">{ "Carpeta destino (opcional)" }</label>
                                            <select
                                                class="select input-full"
                                                value={ws_save_folder_id.map(|id| id.to_string()).unwrap_or_default()}
                                                onchange={{
                                                    let f_target = ws_save_folder_id.clone();
                                                    Callback::from(move |e: Event| {
                                                        if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                            let v = el.value();
                                                            if v.trim().is_empty() {
                                                                f_target.set(None);
                                                            } else if let Ok(fid) = v.trim().parse::<i64>() {
                                                                f_target.set(Some(fid));
                                                            }
                                                        }
                                                    })
                                                }}
                                            >
                                                <option value="">{ "Raíz del Workspace" }</option>
                                                { for save_flat_folders.iter().map(|item| {
                                                    html! { <option value={item.folder.id.to_string()}>{ &item.path_label }</option> }
                                                }) }
                                            </select>
                                        </div>
                                    </div>
                                }
                            } }

                            <div>
                                <label class="field-label">{ "Nombre del archivo (.sql)" }</label>
                                <input
                                    class="input input-full mono"
                                    type="text"
                                    required=true
                                    placeholder="Ej. analisis_ventas.sql"
                                    value={(*ws_save_filename).clone()}
                                    oninput={{
                                        let s = ws_save_filename.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                s.set(el.value());
                                            }
                                        })
                                    }}
                                />
                            </div>

                            <div class="row" style="justify-content: flex-end; gap: 8px;">
                                <button
                                    type="button"
                                    class="btn"
                                    onclick={{
                                        let open = ws_save_modal_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*saving_ws_file}>
                                    { if *saving_ws_file { "Guardando…" } else { "Guardar archivo .sql" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }

            { if let Some(conf) = (*ws_conflict).as_ref() {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let ws_conflict = ws_conflict.clone();
                            Callback::from(move |_| ws_conflict.set(None))
                        }}
                    >
                        <div
                            class="modal-card"
                            style="width: 500px;"
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_alert(15) }
                                    <span>{ format!("Conflicto de edición en '{}'", conf.file_name) }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let ws_conflict = ws_conflict.clone();
                                        Callback::from(move |_| ws_conflict.set(None))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            <div class="alert alert-warn">
                                { icon_alert(15) }
                                <div>{ &conf.message }</div>
                            </div>

                            <div class="stack muted mono" style="gap: 4px; font-size: 11.5px;">
                                <span>{ format!("Revisión abierta en tu pestaña: {}", conf.expected_updated_at) }</span>
                                <span>{ format!("Revisión actual en SQLite:      {}", conf.current_updated_at) }</span>
                            </div>

                            <div class="row-wrap" style="justify-content: flex-end; gap: 8px;">
                                <button
                                    type="button"
                                    class="btn"
                                    disabled={*resolving_conflict}
                                    onclick={{
                                        let ws_conflict = ws_conflict.clone();
                                        let open_save_as_workspace = open_save_as_workspace.clone();
                                        Callback::from(move |_| {
                                            ws_conflict.set(None);
                                            open_save_as_workspace.emit(());
                                        })
                                    }}
                                >
                                    { "Guardar como nuevo…" }
                                </button>
                                <button
                                    type="button"
                                    class="btn"
                                    disabled={*resolving_conflict}
                                    onclick={on_conflict_reload}
                                >
                                    { "Recargar del servidor" }
                                </button>
                                <button
                                    type="button"
                                    class="btn btn-primary"
                                    disabled={*resolving_conflict}
                                    onclick={on_conflict_overwrite}
                                >
                                    { if *resolving_conflict { "Aplicando…" } else { "Sobrescribir" } }
                                </button>
                            </div>
                        </div>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}
