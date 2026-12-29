use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};
use yew::prelude::*;

use crate::api;
use crate::components::icons::{
    icon_alert, icon_arrow_right, icon_chevron_right, icon_clock, icon_close, icon_copy,
    icon_edit, icon_folder, icon_folder_plus, icon_play, icon_plus, icon_refresh, icon_save,
    icon_search, icon_trash, icon_worksheet,
};
use crate::models::{
    copy_text_to_clipboard, flatten_folder_tree, folder_breadcrumb_chain, folder_descendant_ids,
    folder_path_label, DatabaseTreeResponse, WorkspaceFileRecord, WorkspaceFileSummary,
    WorkspaceFolderRecord, WorkspaceRecord,
};

#[derive(Properties, PartialEq)]
pub struct WorkspacesPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub hide_sidebar: bool,
    pub ws_refresh_tick: u32,
    pub selected_ws_id: Option<i64>,
    pub on_select_ws: Callback<Option<i64>>,
    pub on_open_workspace_file: Callback<(WorkspaceRecord, WorkspaceFileRecord)>,
    pub on_data_changed: Callback<()>,
    pub on_notify: Callback<String>,
}

fn starter_sql_for(db_tree: &Option<DatabaseTreeResponse>) -> String {
    db_tree
        .as_ref()
        .and_then(|t| t.all_qualified().into_iter().next())
        .map(|(_, tbl)| format!("SELECT *\nFROM \"{tbl}\"\nLIMIT 100;"))
        .unwrap_or_else(|| {
            "-- Consulta SQL de solo lectura\nSELECT name AS tabla\nFROM sqlite_master\nWHERE type = 'table'\nORDER BY name;"
                .to_string()
        })
}

fn normalize_sql_filename(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.to_lowercase().ends_with(".sql") {
        trimmed.to_string()
    } else {
        format!("{trimmed}.sql")
    }
}

fn parse_optional_folder_select(raw: &str) -> Option<i64> {
    if raw.trim().is_empty() {
        None
    } else {
        raw.trim().parse::<i64>().ok()
    }
}

#[function_component(WorkspacesPage)]
pub fn workspaces_page(props: &WorkspacesPageProps) -> Html {
    let workspaces = use_state(Vec::<WorkspaceRecord>::new);
    let ws_loading = use_state(|| true);
    let ws_error = use_state(|| None::<String>);
    let ws_search = use_state(String::new);
    let ws_tick = use_state(|| 0u32);

    let selected_ws_id = use_state(|| None::<i64>);
    let selected_ws_detail = use_state(|| None::<WorkspaceRecord>);

    // Folders & Files state for active workspace
    let folders = use_state(Vec::<WorkspaceFolderRecord>::new);
    let current_folder_id = use_state(|| None::<i64>);
    let current_folder_detail = use_state(|| None::<WorkspaceFolderRecord>);
    let all_files = use_state(Vec::<WorkspaceFileSummary>::new);
    let folder_files = use_state(Vec::<WorkspaceFileSummary>::new);
    let file_scope = use_state(|| "location"); // "location" | "all"
    let files_loading = use_state(|| false);
    let files_error = use_state(|| None::<String>);
    let file_search = use_state(String::new);
    let ws_contents_tick = use_state(|| 0u32);

    // Selected file quick inspector / inline editor
    let selected_file = use_state(|| None::<WorkspaceFileRecord>);
    let loading_file = use_state(|| false);
    let edit_name = use_state(String::new);
    let edit_content = use_state(String::new);
    let saving_file = use_state(|| false);
    let inspector_err = use_state(|| None::<String>);

    // Create Workspace modal
    let create_ws_open = use_state(|| false);
    let new_ws_name = use_state(String::new);
    let new_ws_desc = use_state(String::new);
    let creating_ws = use_state(|| false);
    let create_ws_err = use_state(|| None::<String>);

    // Create Folder modal
    let create_folder_open = use_state(|| false);
    let new_folder_name = use_state(String::new);
    let new_folder_parent_id = use_state(|| None::<i64>);
    let creating_folder = use_state(|| false);
    let create_folder_err = use_state(|| None::<String>);

    // Rename Folder modal
    let rename_folder_target = use_state(|| None::<WorkspaceFolderRecord>);
    let rename_folder_val = use_state(String::new);
    let renaming_folder = use_state(|| false);
    let rename_folder_err = use_state(|| None::<String>);

    // Move Folder modal
    let move_folder_target = use_state(|| None::<WorkspaceFolderRecord>);
    let move_folder_parent_id = use_state(|| None::<i64>);
    let moving_folder = use_state(|| false);
    let move_folder_err = use_state(|| None::<String>);

    // Delete Folder confirmation modal
    let delete_folder_target = use_state(|| None::<WorkspaceFolderRecord>);
    let deleting_folder = use_state(|| false);
    let delete_folder_err = use_state(|| None::<String>);

    // Create SQL file modal
    let create_file_open = use_state(|| false);
    let new_file_name = use_state(String::new);
    let new_file_content = use_state(String::new);
    let new_file_folder_id = use_state(|| None::<i64>);
    let creating_file = use_state(|| false);
    let create_file_err = use_state(|| None::<String>);

    // Duplicate SQL file modal
    let dup_target = use_state(|| None::<WorkspaceFileSummary>);
    let dup_name = use_state(String::new);
    let duplicating = use_state(|| false);
    let dup_err = use_state(|| None::<String>);

    // Move SQL file modal
    let move_file_target = use_state(|| None::<WorkspaceFileSummary>);
    let move_file_folder_id = use_state(|| None::<i64>);
    let moving_file = use_state(|| false);
    let move_file_err = use_state(|| None::<String>);

    // Delete SQL file confirmation modal
    let delete_target = use_state(|| None::<WorkspaceFileSummary>);
    let deleting = use_state(|| false);
    let delete_err = use_state(|| None::<String>);

    // Sync selected workspace when changed externally from the Explorer Panel
    {
        let selected_ws_id = selected_ws_id.clone();
        use_effect_with(props.selected_ws_id, move |ext| {
            if let Some(id) = *ext {
                if *selected_ws_id != Some(id) {
                    selected_ws_id.set(Some(id));
                }
            }
            || ()
        });
    }

    // Fetch all workspaces on mount / ws_tick / external ws_refresh_tick
    {
        let tick = (*ws_tick, props.ws_refresh_tick);
        let workspaces = workspaces.clone();
        let ws_loading = ws_loading.clone();
        let ws_error = ws_error.clone();
        let selected_ws_id = selected_ws_id.clone();
        let ext_sel = props.selected_ws_id;
        let on_select_ws = props.on_select_ws.clone();
        use_effect_with(tick, move |_| {
            spawn_local(async move {
                ws_loading.set(true);
                ws_error.set(None);
                match api::get_workspaces().await {
                    Ok(list) => {
                        let preferred = ext_sel.or(*selected_ws_id);
                        let keep = preferred.filter(|id| list.iter().any(|w| w.id == *id));
                        if keep.is_none() {
                            let next = list.first().map(|w| w.id);
                            selected_ws_id.set(next);
                            if ext_sel != next {
                                on_select_ws.emit(next);
                            }
                        } else if *selected_ws_id != keep {
                            selected_ws_id.set(keep);
                        }
                        workspaces.set(list);
                    }
                    Err(e) => {
                        ws_error.set(Some(e));
                        workspaces.set(Vec::new());
                    }
                }
                ws_loading.set(false);
            });
            || ()
        });
    }

    // Notify shell Explorer Panel whenever workspaces, folders, or files change
    {
        let on_data_changed = props.on_data_changed.clone();
        let deps = (*ws_tick, *ws_contents_tick);
        use_effect_with(deps, move |(t1, t2)| {
            if *t1 > 0 || *t2 > 0 {
                on_data_changed.emit(());
            }
            || ()
        });
    }

    // Reset current folder when workspace changes
    {
        let sel_id = *selected_ws_id;
        let current_folder_id = current_folder_id.clone();
        let current_folder_detail = current_folder_detail.clone();
        let selected_file = selected_file.clone();
        use_effect_with(sel_id, move |_| {
            current_folder_id.set(None);
            current_folder_detail.set(None);
            selected_file.set(None);
            || ()
        });
    }

    // Fetch workspace detail, folders, all workspace files, and active folder files
    {
        let sel_id = *selected_ws_id;
        let cur_folder = *current_folder_id;
        let tick = (*ws_contents_tick, props.ws_refresh_tick);
        let selected_ws_detail = selected_ws_detail.clone();
        let folders = folders.clone();
        let current_folder_id = current_folder_id.clone();
        let current_folder_detail = current_folder_detail.clone();
        let all_files = all_files.clone();
        let folder_files = folder_files.clone();
        let files_loading = files_loading.clone();
        let files_error = files_error.clone();
        let selected_file = selected_file.clone();
        let inspector_err = inspector_err.clone();
        use_effect_with((sel_id, cur_folder, tick), move |(id_opt, folder_opt, _)| {
            inspector_err.set(None);
            if let Some(ws_id) = *id_opt {
                let target_folder = *folder_opt;
                spawn_local(async move {
                    files_loading.set(true);
                    files_error.set(None);

                    if let Ok(detail) = api::get_workspace(ws_id).await {
                        selected_ws_detail.set(Some(detail));
                    }

                    let fetched_folders = match api::get_workspace_folders(ws_id).await {
                        Ok(list) => {
                            folders.set(list.clone());
                            list
                        }
                        Err(_) => {
                            folders.set(Vec::new());
                            Vec::new()
                        }
                    };

                    if let Some(fid) = target_folder {
                        if fetched_folders.iter().any(|f| f.id == fid) {
                            if let Ok(fdetail) = api::get_workspace_folder(ws_id, fid).await {
                                current_folder_detail.set(Some(fdetail));
                            }
                            match api::get_folder_files(ws_id, fid).await {
                                Ok(list) => folder_files.set(list),
                                Err(e) => {
                                    files_error.set(Some(e));
                                    folder_files.set(Vec::new());
                                }
                            }
                        } else {
                            current_folder_id.set(None);
                            current_folder_detail.set(None);
                            folder_files.set(Vec::new());
                        }
                    } else {
                        current_folder_detail.set(None);
                        folder_files.set(Vec::new());
                    }

                    match api::get_workspace_files(ws_id).await {
                        Ok(list) => {
                            if let Some(cur) = (*selected_file).as_ref() {
                                if cur.workspace_id != ws_id
                                    || !list.iter().any(|f| f.id == cur.id)
                                {
                                    selected_file.set(None);
                                }
                            }
                            all_files.set(list);
                        }
                        Err(e) => {
                            files_error.set(Some(e));
                            all_files.set(Vec::new());
                        }
                    }
                    files_loading.set(false);
                });
            } else {
                selected_ws_detail.set(None);
                folders.set(Vec::new());
                current_folder_detail.set(None);
                all_files.set(Vec::new());
                folder_files.set(Vec::new());
                selected_file.set(None);
            }
            || ()
        });
    }

    let active_ws: Option<WorkspaceRecord> = (*selected_ws_detail).clone().or_else(|| {
        (*selected_ws_id).and_then(|id| workspaces.iter().find(|w| w.id == id).cloned())
    });

    let open_create_ws = {
        let create_ws_open = create_ws_open.clone();
        let new_ws_name = new_ws_name.clone();
        let new_ws_desc = new_ws_desc.clone();
        let create_ws_err = create_ws_err.clone();
        let existing_len = workspaces.len();
        Callback::from(move |_| {
            new_ws_name.set(if existing_len == 0 {
                "My Workspace".to_string()
            } else {
                String::new()
            });
            new_ws_desc.set(String::new());
            create_ws_err.set(None);
            create_ws_open.set(true);
        })
    };

    let on_submit_create_ws = {
        let new_ws_name = new_ws_name.clone();
        let new_ws_desc = new_ws_desc.clone();
        let creating_ws = creating_ws.clone();
        let create_ws_err = create_ws_err.clone();
        let create_ws_open = create_ws_open.clone();
        let selected_ws_id = selected_ws_id.clone();
        let ws_tick = ws_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let name = new_ws_name.trim().to_string();
            let desc = new_ws_desc.trim().to_string();
            if name.is_empty() {
                create_ws_err.set(Some("Indica un nombre para el Workspace.".to_string()));
                return;
            }
            let creating_ws = creating_ws.clone();
            let create_ws_err = create_ws_err.clone();
            let create_ws_open = create_ws_open.clone();
            let selected_ws_id = selected_ws_id.clone();
            let ws_tick = ws_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                creating_ws.set(true);
                create_ws_err.set(None);
                match api::create_workspace(&name, &desc).await {
                    Ok(ws) => {
                        selected_ws_id.set(Some(ws.id));
                        ws_tick.set(ws_tick.wrapping_add(1));
                        create_ws_open.set(false);
                        on_notify.emit(format!("Workspace '{}' creado en SQLite.", ws.name));
                    }
                    Err(err) => create_ws_err.set(Some(err)),
                }
                creating_ws.set(false);
            });
        })
    };

    let open_create_folder = {
        let create_folder_open = create_folder_open.clone();
        let new_folder_name = new_folder_name.clone();
        let new_folder_parent_id = new_folder_parent_id.clone();
        let create_folder_err = create_folder_err.clone();
        let cur_fid = *current_folder_id;
        Callback::from(move |_| {
            new_folder_name.set(String::new());
            new_folder_parent_id.set(cur_fid);
            create_folder_err.set(None);
            create_folder_open.set(true);
        })
    };

    let on_submit_create_folder = {
        let active_ws_id = active_ws.as_ref().map(|w| w.id);
        let new_folder_name = new_folder_name.clone();
        let new_folder_parent_id = new_folder_parent_id.clone();
        let creating_folder = creating_folder.clone();
        let create_folder_err = create_folder_err.clone();
        let create_folder_open = create_folder_open.clone();
        let ws_contents_tick = ws_contents_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(ws_id) = active_ws_id else {
                create_folder_err.set(Some("Selecciona un Workspace primero.".to_string()));
                return;
            };
            let clean_name = new_folder_name.trim().to_string();
            if clean_name.is_empty() {
                create_folder_err.set(Some("Indica un nombre para la carpeta.".to_string()));
                return;
            }
            let parent_opt = *new_folder_parent_id;
            let creating_folder = creating_folder.clone();
            let create_folder_err = create_folder_err.clone();
            let create_folder_open = create_folder_open.clone();
            let ws_contents_tick = ws_contents_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                creating_folder.set(true);
                create_folder_err.set(None);
                match api::create_workspace_folder(ws_id, &clean_name, parent_opt).await {
                    Ok(folder) => {
                        ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                        create_folder_open.set(false);
                        on_notify.emit(format!("Carpeta '{}' creada.", folder.name));
                    }
                    Err(err) => create_folder_err.set(Some(err)),
                }
                creating_folder.set(false);
            });
        })
    };

    let on_submit_rename_folder = {
        let rename_folder_target = rename_folder_target.clone();
        let rename_folder_val = rename_folder_val.clone();
        let renaming_folder = renaming_folder.clone();
        let rename_folder_err = rename_folder_err.clone();
        let ws_contents_tick = ws_contents_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(target) = (*rename_folder_target).clone() else {
                return;
            };
            let next_name = rename_folder_val.trim().to_string();
            if next_name.is_empty() {
                rename_folder_err.set(Some("El nombre de la carpeta no puede estar vacío.".to_string()));
                return;
            }
            let rename_folder_target = rename_folder_target.clone();
            let renaming_folder = renaming_folder.clone();
            let rename_folder_err = rename_folder_err.clone();
            let ws_contents_tick = ws_contents_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                renaming_folder.set(true);
                rename_folder_err.set(None);
                match api::rename_workspace_folder(target.workspace_id, target.id, &next_name).await
                {
                    Ok(updated) => {
                        rename_folder_target.set(None);
                        ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                        on_notify.emit(format!("Carpeta renombrada a '{}'.", updated.name));
                    }
                    Err(err) => rename_folder_err.set(Some(err)),
                }
                renaming_folder.set(false);
            });
        })
    };

    let on_submit_move_folder = {
        let move_folder_target = move_folder_target.clone();
        let move_folder_parent_id = move_folder_parent_id.clone();
        let moving_folder = moving_folder.clone();
        let move_folder_err = move_folder_err.clone();
        let ws_contents_tick = ws_contents_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(target) = (*move_folder_target).clone() else {
                return;
            };
            let next_parent = *move_folder_parent_id;
            let move_folder_target = move_folder_target.clone();
            let moving_folder = moving_folder.clone();
            let move_folder_err = move_folder_err.clone();
            let ws_contents_tick = ws_contents_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                moving_folder.set(true);
                move_folder_err.set(None);
                match api::move_workspace_folder(target.workspace_id, target.id, next_parent).await
                {
                    Ok(moved) => {
                        move_folder_target.set(None);
                        ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                        on_notify.emit(format!("Carpeta '{}' movida.", moved.name));
                    }
                    Err(err) => move_folder_err.set(Some(err)),
                }
                moving_folder.set(false);
            });
        })
    };

    let on_confirm_delete_folder = {
        let delete_folder_target = delete_folder_target.clone();
        let deleting_folder = deleting_folder.clone();
        let delete_folder_err = delete_folder_err.clone();
        let current_folder_id = current_folder_id.clone();
        let ws_contents_tick = ws_contents_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |_| {
            let Some(target) = (*delete_folder_target).clone() else {
                return;
            };
            let delete_folder_target = delete_folder_target.clone();
            let deleting_folder = deleting_folder.clone();
            let delete_folder_err = delete_folder_err.clone();
            let current_folder_id = current_folder_id.clone();
            let ws_contents_tick = ws_contents_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                deleting_folder.set(true);
                delete_folder_err.set(None);
                match api::delete_workspace_folder(target.workspace_id, target.id).await {
                    Ok(_) => {
                        if *current_folder_id == Some(target.id) {
                            current_folder_id.set(target.parent_folder_id);
                        }
                        delete_folder_target.set(None);
                        ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                        on_notify.emit(format!("Carpeta '{}' eliminada.", target.name));
                    }
                    Err(err) => delete_folder_err.set(Some(err)),
                }
                deleting_folder.set(false);
            });
        })
    };

    let open_create_file = {
        let create_file_open = create_file_open.clone();
        let new_file_name = new_file_name.clone();
        let new_file_content = new_file_content.clone();
        let new_file_folder_id = new_file_folder_id.clone();
        let create_file_err = create_file_err.clone();
        let default_sql = starter_sql_for(&props.db_tree);
        let next_num = all_files.len() + 1;
        let cur_fid = *current_folder_id;
        Callback::from(move |_| {
            new_file_name.set(format!("consulta_{next_num}.sql"));
            new_file_content.set(default_sql.clone());
            new_file_folder_id.set(cur_fid);
            create_file_err.set(None);
            create_file_open.set(true);
        })
    };

    let on_submit_create_file = {
        let active_ws_id = active_ws.as_ref().map(|w| w.id);
        let new_file_name = new_file_name.clone();
        let new_file_content = new_file_content.clone();
        let new_file_folder_id = new_file_folder_id.clone();
        let creating_file = creating_file.clone();
        let create_file_err = create_file_err.clone();
        let create_file_open = create_file_open.clone();
        let selected_file = selected_file.clone();
        let edit_name = edit_name.clone();
        let edit_content = edit_content.clone();
        let ws_contents_tick = ws_contents_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(ws_id) = active_ws_id else {
                create_file_err.set(Some("Selecciona un Workspace primero.".to_string()));
                return;
            };
            let clean_name = normalize_sql_filename(&new_file_name);
            if clean_name.is_empty() {
                create_file_err.set(Some("Indica un nombre de archivo (ej. ventas.sql).".to_string()));
                return;
            }
            let content = (*new_file_content).clone();
            let dest_folder = *new_file_folder_id;
            let creating_file = creating_file.clone();
            let create_file_err = create_file_err.clone();
            let create_file_open = create_file_open.clone();
            let selected_file = selected_file.clone();
            let edit_name = edit_name.clone();
            let edit_content = edit_content.clone();
            let ws_contents_tick = ws_contents_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                creating_file.set(true);
                create_file_err.set(None);
                match api::create_workspace_file(ws_id, &clean_name, &content, dest_folder).await {
                    Ok(final_file) => {
                        edit_name.set(final_file.name.clone());
                        edit_content.set(final_file.content.clone());
                        selected_file.set(Some(final_file.clone()));
                        ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                        create_file_open.set(false);
                        on_notify.emit(format!("Archivo '{}' creado en SQLite.", final_file.name));
                    }
                    Err(err) => create_file_err.set(Some(err)),
                }
                creating_file.set(false);
            });
        })
    };

    let select_and_load_file = {
        let selected_file = selected_file.clone();
        let loading_file = loading_file.clone();
        let edit_name = edit_name.clone();
        let edit_content = edit_content.clone();
        let inspector_err = inspector_err.clone();
        Callback::from(move |(ws_id, file_id): (i64, i64)| {
            let selected_file = selected_file.clone();
            let loading_file = loading_file.clone();
            let edit_name = edit_name.clone();
            let edit_content = edit_content.clone();
            let inspector_err = inspector_err.clone();
            spawn_local(async move {
                loading_file.set(true);
                inspector_err.set(None);
                match api::get_workspace_file(ws_id, file_id).await {
                    Ok(full) => {
                        edit_name.set(full.name.clone());
                        edit_content.set(full.content.clone());
                        selected_file.set(Some(full));
                    }
                    Err(err) => inspector_err.set(Some(err)),
                }
                loading_file.set(false);
            });
        })
    };

    let on_save_inspector = {
        let selected_file = selected_file.clone();
        let edit_name = edit_name.clone();
        let edit_content = edit_content.clone();
        let saving_file = saving_file.clone();
        let inspector_err = inspector_err.clone();
        let ws_contents_tick = ws_contents_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(cur) = (*selected_file).clone() else {
                return;
            };
            let clean_name = edit_name.trim().to_string();
            if clean_name.is_empty() {
                inspector_err.set(Some("El nombre del archivo no puede estar vacío.".to_string()));
                return;
            }
            let next_content = (*edit_content).clone();
            let selected_file = selected_file.clone();
            let edit_name = edit_name.clone();
            let edit_content = edit_content.clone();
            let saving_file = saving_file.clone();
            let inspector_err = inspector_err.clone();
            let ws_contents_tick = ws_contents_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                saving_file.set(true);
                inspector_err.set(None);
                match api::update_workspace_file(
                    cur.workspace_id,
                    cur.id,
                    &clean_name,
                    &next_content,
                )
                .await
                {
                    Ok(updated) => {
                        edit_name.set(updated.name.clone());
                        edit_content.set(updated.content.clone());
                        selected_file.set(Some(updated.clone()));
                        ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                        on_notify.emit(format!("Cambios guardados en '{}'.", updated.name));
                    }
                    Err(err) => inspector_err.set(Some(err)),
                }
                saving_file.set(false);
            });
        })
    };

    let on_submit_duplicate = {
        let dup_target = dup_target.clone();
        let dup_name = dup_name.clone();
        let duplicating = duplicating.clone();
        let dup_err = dup_err.clone();
        let selected_file = selected_file.clone();
        let edit_name = edit_name.clone();
        let edit_content = edit_content.clone();
        let ws_contents_tick = ws_contents_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(target) = (*dup_target).clone() else {
                return;
            };
            let custom_opt = {
                let t = dup_name.trim().to_string();
                if t.is_empty() {
                    None
                } else {
                    Some(t)
                }
            };
            let dup_target = dup_target.clone();
            let duplicating = duplicating.clone();
            let dup_err = dup_err.clone();
            let selected_file = selected_file.clone();
            let edit_name = edit_name.clone();
            let edit_content = edit_content.clone();
            let ws_contents_tick = ws_contents_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                duplicating.set(true);
                dup_err.set(None);
                match api::duplicate_workspace_file(
                    target.workspace_id,
                    target.id,
                    custom_opt.as_deref(),
                )
                .await
                {
                    Ok(copy) => {
                        edit_name.set(copy.name.clone());
                        edit_content.set(copy.content.clone());
                        selected_file.set(Some(copy.clone()));
                        dup_target.set(None);
                        ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                        on_notify.emit(format!("Archivo duplicado como '{}'.", copy.name));
                    }
                    Err(err) => dup_err.set(Some(err)),
                }
                duplicating.set(false);
            });
        })
    };

    let on_submit_move_file = {
        let move_file_target = move_file_target.clone();
        let move_file_folder_id = move_file_folder_id.clone();
        let moving_file = moving_file.clone();
        let move_file_err = move_file_err.clone();
        let selected_file = selected_file.clone();
        let ws_contents_tick = ws_contents_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let Some(target) = (*move_file_target).clone() else {
                return;
            };
            let dest = *move_file_folder_id;
            let move_file_target = move_file_target.clone();
            let moving_file = moving_file.clone();
            let move_file_err = move_file_err.clone();
            let selected_file = selected_file.clone();
            let ws_contents_tick = ws_contents_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                moving_file.set(true);
                move_file_err.set(None);
                match api::move_workspace_file(target.workspace_id, target.id, dest).await {
                    Ok(moved) => {
                        if selected_file
                            .as_ref()
                            .map(|f| f.id == moved.id)
                            .unwrap_or(false)
                        {
                            selected_file.set(Some(moved.clone()));
                        }
                        move_file_target.set(None);
                        ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                        on_notify.emit(format!("Archivo '{}' movido.", moved.name));
                    }
                    Err(err) => move_file_err.set(Some(err)),
                }
                moving_file.set(false);
            });
        })
    };

    let on_confirm_delete = {
        let delete_target = delete_target.clone();
        let deleting = deleting.clone();
        let delete_err = delete_err.clone();
        let selected_file = selected_file.clone();
        let ws_contents_tick = ws_contents_tick.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |_| {
            let Some(target) = (*delete_target).clone() else {
                return;
            };
            let delete_target = delete_target.clone();
            let deleting = deleting.clone();
            let delete_err = delete_err.clone();
            let selected_file = selected_file.clone();
            let ws_contents_tick = ws_contents_tick.clone();
            let on_notify = on_notify.clone();
            spawn_local(async move {
                deleting.set(true);
                delete_err.set(None);
                match api::delete_workspace_file(target.workspace_id, target.id).await {
                    Ok(_) => {
                        if selected_file
                            .as_ref()
                            .map(|f| f.id == target.id)
                            .unwrap_or(false)
                        {
                            selected_file.set(None);
                        }
                        delete_target.set(None);
                        ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                        on_notify.emit(format!("Archivo '{}' eliminado.", target.name));
                    }
                    Err(err) => delete_err.set(Some(err)),
                }
                deleting.set(false);
            });
        })
    };

    let ws_term = ws_search.trim().to_lowercase();
    let filtered_ws: Vec<&WorkspaceRecord> = workspaces
        .iter()
        .filter(|w| {
            ws_term.is_empty()
                || w.name.to_lowercase().contains(&ws_term)
                || w.description.to_lowercase().contains(&ws_term)
        })
        .collect();

    let flat_folders = flatten_folder_tree(&folders);
    let subfolders_here: Vec<&WorkspaceFolderRecord> = folders
        .iter()
        .filter(|f| f.parent_folder_id == *current_folder_id)
        .collect();

    let file_term = file_search.trim().to_lowercase();
    let scoped_files: Vec<WorkspaceFileSummary> = if *file_scope == "all" {
        (*all_files).clone()
    } else if current_folder_id.is_some() {
        (*folder_files).clone()
    } else {
        all_files
            .iter()
            .filter(|f| f.folder_id.is_none())
            .cloned()
            .collect()
    };

    let filtered_files: Vec<WorkspaceFileSummary> = scoped_files
        .into_iter()
        .filter(|f| file_term.is_empty() || f.name.to_lowercase().contains(&file_term))
        .collect();

    let breadcrumb_chain = (*current_folder_id)
        .map(|fid| folder_breadcrumb_chain(&folders, fid))
        .unwrap_or_default();

    let is_undeployed = (*ws_error)
        .as_deref()
        .map(api::is_workspaces_undeployed_err)
        .unwrap_or(false);

    html! {
        <div class="db-split">
            { if !props.hide_sidebar {
                html! {
                    <aside class="db-tree-pane">
                <div class="panel-header">
                    <span class="panel-title">
                        { format!("Workspaces ({})", workspaces.len()) }
                    </span>
                    <div class="row" style="gap: 4px;">
                        <button
                            class="icon-btn icon-btn-sm"
                            title="Actualizar Workspaces"
                            onclick={{
                                let ws_tick = ws_tick.clone();
                                let ws_contents_tick = ws_contents_tick.clone();
                                Callback::from(move |_| {
                                    ws_tick.set(ws_tick.wrapping_add(1));
                                    ws_contents_tick.set(ws_contents_tick.wrapping_add(1));
                                })
                            }}
                        >
                            { icon_refresh(13) }
                        </button>
                        <button
                            class="btn btn-sm btn-primary"
                            title="Crear nuevo Workspace"
                            disabled={is_undeployed}
                            onclick={open_create_ws.clone()}
                        >
                            { icon_plus(12) }
                            <span>{ "Crear" }</span>
                        </button>
                    </div>
                </div>

                <div class="tree-search">
                    <div class="search-wrap">
                        <span class="search-icon">{ icon_search(12) }</span>
                        <input
                            class="input input-sm"
                            type="text"
                            placeholder="Filtrar workspaces…"
                            value={(*ws_search).clone()}
                            oninput={{
                                let ws_search = ws_search.clone();
                                Callback::from(move |e: InputEvent| {
                                    if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                        ws_search.set(el.value());
                                    }
                                })
                            }}
                        />
                    </div>
                </div>

                <div class="tree-scroll" style="padding: 6px;">
                    { if *ws_loading && workspaces.is_empty() {
                        html! { <div class="muted" style="padding: 12px; font-size: 12px;">{ "Cargando workspaces…" }</div> }
                    } else if filtered_ws.is_empty() {
                        html! {
                            <div class="empty-state" style="padding: 24px 10px;">
                                { icon_folder(20) }
                                <div class="empty-state-title" style="font-size: 12.5px;">
                                    { if workspaces.is_empty() { "Sin Workspaces aún" } else { "Sin coincidencias" } }
                                </div>
                                <div class="empty-state-desc" style="font-size: 11px;">
                                    { "Crea un espacio personal (como My Workspace) para organizar tus carpetas y archivos SQL." }
                                </div>
                            </div>
                        }
                    } else {
                        html! {
                            <div class="stack" style="gap: 4px;">
                                { for filtered_ws.into_iter().map(|ws| {
                                    let active = *selected_ws_id == Some(ws.id);
                                    let ws_id = ws.id;
                                    let sel_cb = {
                                        let selected_ws_id = selected_ws_id.clone();
                                        let on_select_ws = props.on_select_ws.clone();
                                        Callback::from(move |_| {
                                            selected_ws_id.set(Some(ws_id));
                                            on_select_ws.emit(Some(ws_id));
                                        })
                                    };
                                    let cls = if active { "ws-list-card active" } else { "ws-list-card" };
                                    let root_count = all_files.iter().filter(|f| f.folder_id.is_none()).count();
                                    html! {
                                        <div>
                                            <button class={cls} onclick={sel_cb}>
                                                <div class="row" style="gap: 7px;">
                                                    <span style={if active { "color: var(--brand); display: flex;" } else { "color: var(--text-muted); display: flex;" }}>
                                                        { icon_folder(14) }
                                                    </span>
                                                    <span class="truncate" style="font-weight: 600; font-size: 12.5px; color: var(--text); flex: 1;">
                                                        { &ws.name }
                                                    </span>
                                                    <span class="mono muted" style="font-size: 10px;">{ format!("#{}", ws.id) }</span>
                                                </div>
                                                { if !ws.description.trim().is_empty() {
                                                    html! {
                                                        <div class="muted truncate" style="font-size: 11px; padding-left: 21px;">
                                                            { &ws.description }
                                                        </div>
                                                    }
                                                } else { html! {} } }
                                                <div class="row muted mono" style="font-size: 10px; padding-left: 21px; gap: 6px;">
                                                    { icon_clock(10) }
                                                    <span>{ &ws.updated_at }</span>
                                                </div>
                                            </button>

                                            { if active {
                                                html! {
                                                    <div class="ws-tree-group">
                                                        <button
                                                            class={if current_folder_id.is_none() { "tree-row active" } else { "tree-row" }}
                                                            style="font-size: 11.5px; padding-left: 8px;"
                                                            onclick={{
                                                                let cur = current_folder_id.clone();
                                                                Callback::from(move |_| cur.set(None))
                                                            }}
                                                        >
                                                            <span style="color: var(--brand); display: flex;">{ icon_folder(12) }</span>
                                                            <span class="truncate" style="flex: 1;">{ "Raíz" }</span>
                                                            <span class="muted tabular" style="font-size: 10px;">{ root_count }</span>
                                                        </button>

                                                        { for flat_folders.iter().map(|item| {
                                                            let fid = item.folder.id;
                                                            let is_cur = *current_folder_id == Some(fid);
                                                            let indent = 8 + (item.depth + 1).min(4) * 12;
                                                            let f_count = all_files.iter().filter(|f| f.folder_id == Some(fid)).count();
                                                            let cur = current_folder_id.clone();
                                                            html! {
                                                                <button
                                                                    class={if is_cur { "tree-row active" } else { "tree-row" }}
                                                                    style={format!("font-size: 11.5px; padding-left: {indent}px;")}
                                                                    onclick={Callback::from(move |_| cur.set(Some(fid)))}
                                                                    title={item.path_label.clone()}
                                                                >
                                                                    <span style="color: var(--brand); display: flex;">{ icon_folder(12) }</span>
                                                                    <span class="truncate" style="flex: 1;">{ &item.folder.name }</span>
                                                                    <span class="muted tabular" style="font-size: 10px;">{ f_count }</span>
                                                                </button>
                                                            }
                                                        }) }
                                                    </div>
                                                }
                                            } else { html! {} } }
                                        </div>
                                    }
                                }) }
                            </div>
                        }
                    } }
                </div>
            </aside>
                }
            } else { html! {} } }

            <section class="db-detail-pane">
                { if let Some(err) = (*ws_error).as_ref() {
                    html! {
                        <div class="page-scroll">
                            <div class="page-container">
                                <div class={if is_undeployed { "alert alert-warn" } else { "alert alert-err" }}>
                                    { icon_alert(16) }
                                    <div style="flex: 1; min-width: 0;">
                                        <div style="font-weight: 700; margin-bottom: 4px;">
                                            { if is_undeployed {
                                                "Backend pendiente de despliegue en Render"
                                            } else {
                                                "No se pudieron cargar los Workspaces"
                                            } }
                                        </div>
                                        <div style="font-size: 12px; margin-bottom: 10px;">
                                            { api::format_api_error(err) }
                                        </div>
                                        <button
                                            class="btn btn-sm"
                                            onclick={{
                                                let ws_tick = ws_tick.clone();
                                                Callback::from(move |_| ws_tick.set(ws_tick.wrapping_add(1)))
                                            }}
                                        >
                                            { icon_refresh(12) }
                                            <span>{ "Reintentar conexión" }</span>
                                        </button>
                                    </div>
                                </div>
                            </div>
                        </div>
                    }
                } else if let Some(ws) = active_ws.clone() {
                    html! {
                        <>
                            <div class="db-detail-header" style="padding-bottom: 14px;">
                                <div class="page-header">
                                    <div style="min-width: 0;">
                                        <div class="row-wrap" style="gap: 8px;">
                                            <span style="color: var(--brand); display: flex;">{ icon_folder(18) }</span>
                                            <h1 class="page-title">{ &ws.name }</h1>
                                            <span class="badge mono">{ format!("ID #{}", ws.id) }</span>
                                            <span class="badge tabular">{ format!("{} carpetas", folders.len()) }</span>
                                            <span class="badge badge-brand tabular">{ format!("{} archivos SQL", all_files.len()) }</span>
                                        </div>
                                        <p class="page-desc">
                                            { if ws.description.trim().is_empty() {
                                                "Organiza tus carpetas anidadas y archivos SQL persistidos en SQLite.".to_string()
                                            } else {
                                                ws.description.clone()
                                            } }
                                        </p>
                                        <div class="row-wrap muted mono" style="gap: 14px; margin-top: 8px; font-size: 11px;">
                                            <span>{ format!("Creado: {}", ws.created_at) }</span>
                                            <span>{ format!("Modificado: {}", ws.updated_at) }</span>
                                        </div>
                                    </div>

                                    <div class="row-wrap" style="gap: 8px;">
                                        { if props.hide_sidebar && workspaces.len() > 1 {
                                            let selected_ws_id_c = selected_ws_id.clone();
                                            let on_select_ws = props.on_select_ws.clone();
                                            let cur_val = selected_ws_id.map(|id| id.to_string()).unwrap_or_default();
                                            html! {
                                                <select
                                                    class="select select-sm"
                                                    value={cur_val}
                                                    title="Cambiar workspace"
                                                    onchange={Callback::from(move |e: Event| {
                                                        if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                            if let Ok(id) = el.value().parse::<i64>() {
                                                                selected_ws_id_c.set(Some(id));
                                                                on_select_ws.emit(Some(id));
                                                            }
                                                        }
                                                    })}
                                                >
                                                    { for workspaces.iter().map(|w| {
                                                        html! { <option value={w.id.to_string()}>{ &w.name }</option> }
                                                    }) }
                                                </select>
                                            }
                                        } else { html! {} } }
                                        { if props.hide_sidebar {
                                            html! {
                                                <button
                                                    class="btn"
                                                    disabled={is_undeployed}
                                                    onclick={open_create_ws.clone()}
                                                >
                                                    { icon_plus(13) }
                                                    <span>{ "Nuevo Workspace" }</span>
                                                </button>
                                            }
                                        } else { html! {} } }
                                        <button
                                            class="btn"
                                            onclick={{
                                                let ws_contents_tick = ws_contents_tick.clone();
                                                Callback::from(move |_| ws_contents_tick.set(ws_contents_tick.wrapping_add(1)))
                                            }}
                                            disabled={*files_loading}
                                        >
                                            { icon_refresh(13) }
                                            <span>{ "Actualizar" }</span>
                                        </button>
                                        <button class="btn" onclick={open_create_folder.clone()}>
                                            { icon_folder_plus(13) }
                                            <span>{ "Nueva carpeta" }</span>
                                        </button>
                                        <button class="btn btn-primary" onclick={open_create_file.clone()}>
                                            { icon_plus(13) }
                                            <span>{ "Nuevo archivo SQL" }</span>
                                        </button>
                                    </div>
                                </div>

                                <div class="ws-breadcrumb-bar">
                                    <div class="row-wrap" style="gap: 4px;">
                                        <button
                                            class={if current_folder_id.is_none() { "ws-crumb active" } else { "ws-crumb" }}
                                            onclick={{
                                                let cur = current_folder_id.clone();
                                                Callback::from(move |_| cur.set(None))
                                            }}
                                        >
                                            { icon_folder(12) }
                                            <span>{ "Raíz" }</span>
                                        </button>
                                        { for breadcrumb_chain.iter().enumerate().map(|(idx, f)| {
                                            let fid = f.id;
                                            let is_last = idx + 1 == breadcrumb_chain.len();
                                            let cur = current_folder_id.clone();
                                            html! {
                                                <>
                                                    <span class="breadcrumb-sep">{ icon_chevron_right(12) }</span>
                                                    <button
                                                        class={if is_last { "ws-crumb active" } else { "ws-crumb" }}
                                                        onclick={Callback::from(move |_| cur.set(Some(fid)))}
                                                    >
                                                        <span>{ &f.name }</span>
                                                    </button>
                                                </>
                                            }
                                        }) }
                                    </div>

                                    { if let Some(cur_f) = (*current_folder_detail).clone() {
                                        let cur_f_ren = cur_f.clone();
                                        let cur_f_mov = cur_f.clone();
                                        let cur_f_del = cur_f.clone();
                                        html! {
                                            <div class="row" style="gap: 6px;">
                                                <span class="muted mono" style="font-size: 10.5px;">
                                                    { format!("Modificada: {}", cur_f.updated_at) }
                                                </span>
                                                <button
                                                    class="btn btn-sm"
                                                    onclick={{
                                                        let rename_folder_target = rename_folder_target.clone();
                                                        let rename_folder_val = rename_folder_val.clone();
                                                        let rename_folder_err = rename_folder_err.clone();
                                                        Callback::from(move |_| {
                                                            rename_folder_val.set(cur_f_ren.name.clone());
                                                            rename_folder_err.set(None);
                                                            rename_folder_target.set(Some(cur_f_ren.clone()));
                                                        })
                                                    }}
                                                >
                                                    { icon_edit(11) }
                                                    <span>{ "Renombrar" }</span>
                                                </button>
                                                <button
                                                    class="btn btn-sm"
                                                    onclick={{
                                                        let move_folder_target = move_folder_target.clone();
                                                        let move_folder_parent_id = move_folder_parent_id.clone();
                                                        let move_folder_err = move_folder_err.clone();
                                                        Callback::from(move |_| {
                                                            move_folder_parent_id.set(cur_f_mov.parent_folder_id);
                                                            move_folder_err.set(None);
                                                            move_folder_target.set(Some(cur_f_mov.clone()));
                                                        })
                                                    }}
                                                >
                                                    { icon_arrow_right(11) }
                                                    <span>{ "Mover" }</span>
                                                </button>
                                                <button
                                                    class="btn btn-sm"
                                                    onclick={{
                                                        let delete_folder_target = delete_folder_target.clone();
                                                        let delete_folder_err = delete_folder_err.clone();
                                                        Callback::from(move |_| {
                                                            delete_folder_err.set(None);
                                                            delete_folder_target.set(Some(cur_f_del.clone()));
                                                        })
                                                    }}
                                                >
                                                    { icon_trash(11) }
                                                    <span>{ "Eliminar" }</span>
                                                </button>
                                            </div>
                                        }
                                    } else { html! {} } }
                                </div>
                            </div>

                            <div class="page-scroll">
                                <div class="page-container">
                                    { if let Some(ferr) = (*files_error).as_ref() {
                                        html! {
                                            <div class="alert alert-err">
                                                { icon_alert(15) }
                                                <span>{ ferr }</span>
                                            </div>
                                        }
                                    } else { html! {} } }

                                    <div class="card">
                                        <div class="card-header">
                                            <span class="card-title">
                                                { icon_folder(14) }
                                                <span>
                                                    { if current_folder_id.is_some() {
                                                        format!("Subcarpetas ({})", subfolders_here.len())
                                                    } else {
                                                        format!("Carpetas en raíz ({})", subfolders_here.len())
                                                    } }
                                                </span>
                                            </span>
                                            <button class="btn btn-sm" onclick={open_create_folder.clone()}>
                                                { icon_folder_plus(12) }
                                                <span>{ "Nueva carpeta aquí" }</span>
                                            </button>
                                        </div>

                                        { if subfolders_here.is_empty() {
                                            html! {
                                                <div class="muted" style="padding: 12px 14px; font-size: 12px;">
                                                    { "No hay subcarpetas en esta ubicación." }
                                                </div>
                                            }
                                        } else {
                                            html! {
                                                <div style="overflow-x: auto;">
                                                    <table class="simple-table">
                                                        <thead>
                                                            <tr>
                                                                <th>{ "Carpeta" }</th>
                                                                <th>{ "Creada" }</th>
                                                                <th>{ "Modificada" }</th>
                                                                <th style="text-align: right;">{ "Acciones" }</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>
                                                            { for subfolders_here.into_iter().map(|folder| {
                                                                let fid = folder.id;
                                                                let f_ren = folder.clone();
                                                                let f_mov = folder.clone();
                                                                let f_del = folder.clone();
                                                                let open_folder_cb = {
                                                                    let cur = current_folder_id.clone();
                                                                    Callback::from(move |_| cur.set(Some(fid)))
                                                                };
                                                                let rename_cb = {
                                                                    let rename_folder_target = rename_folder_target.clone();
                                                                    let rename_folder_val = rename_folder_val.clone();
                                                                    let rename_folder_err = rename_folder_err.clone();
                                                                    Callback::from(move |e: MouseEvent| {
                                                                        e.stop_propagation();
                                                                        rename_folder_val.set(f_ren.name.clone());
                                                                        rename_folder_err.set(None);
                                                                        rename_folder_target.set(Some(f_ren.clone()));
                                                                    })
                                                                };
                                                                let move_cb = {
                                                                    let move_folder_target = move_folder_target.clone();
                                                                    let move_folder_parent_id = move_folder_parent_id.clone();
                                                                    let move_folder_err = move_folder_err.clone();
                                                                    Callback::from(move |e: MouseEvent| {
                                                                        e.stop_propagation();
                                                                        move_folder_parent_id.set(f_mov.parent_folder_id);
                                                                        move_folder_err.set(None);
                                                                        move_folder_target.set(Some(f_mov.clone()));
                                                                    })
                                                                };
                                                                let del_cb = {
                                                                    let delete_folder_target = delete_folder_target.clone();
                                                                    let delete_folder_err = delete_folder_err.clone();
                                                                    Callback::from(move |e: MouseEvent| {
                                                                        e.stop_propagation();
                                                                        delete_folder_err.set(None);
                                                                        delete_folder_target.set(Some(f_del.clone()));
                                                                    })
                                                                };
                                                                html! {
                                                                    <tr style="cursor: pointer;" onclick={open_folder_cb}>
                                                                        <td>
                                                                            <div class="row" style="gap: 8px;">
                                                                                <span style="color: var(--brand); display: flex;">{ icon_folder(14) }</span>
                                                                                <span style="font-weight: 600; font-size: 12.5px;">{ &folder.name }</span>
                                                                                <span class="muted mono" style="font-size: 10.5px;">{ format!("#{}", folder.id) }</span>
                                                                            </div>
                                                                        </td>
                                                                        <td class="mono muted" style="font-size: 11px; white-space: nowrap;">{ &folder.created_at }</td>
                                                                        <td class="mono" style="font-size: 11px; white-space: nowrap; color: var(--text-secondary);">{ &folder.updated_at }</td>
                                                                        <td style="text-align: right; white-space: nowrap;">
                                                                            <div class="row" style="justify-content: flex-end; gap: 6px;">
                                                                                <button class="btn btn-sm" title="Renombrar carpeta" onclick={rename_cb}>
                                                                                    { icon_edit(11) }
                                                                                    <span>{ "Renombrar" }</span>
                                                                                </button>
                                                                                <button class="btn btn-sm" title="Mover carpeta" onclick={move_cb}>
                                                                                    { icon_arrow_right(11) }
                                                                                    <span>{ "Mover" }</span>
                                                                                </button>
                                                                                <button class="icon-btn" title="Eliminar carpeta vacía" onclick={del_cb}>
                                                                                    { icon_trash(13) }
                                                                                </button>
                                                                            </div>
                                                                        </td>
                                                                    </tr>
                                                                }
                                                            }) }
                                                        </tbody>
                                                    </table>
                                                </div>
                                            }
                                        } }
                                    </div>

                                    <div class="card">
                                        <div class="card-header">
                                            <div class="row" style="gap: 10px;">
                                                <span class="card-title">
                                                    { icon_worksheet(14) }
                                                    <span>{ "Archivos SQL" }</span>
                                                </span>
                                                <div class="segmented">
                                                    <button
                                                        class={if *file_scope == "location" { "seg-btn active" } else { "seg-btn" }}
                                                        onclick={{
                                                            let s = file_scope.clone();
                                                            Callback::from(move |_| s.set("location"))
                                                        }}
                                                    >
                                                        { "En esta ubicación" }
                                                    </button>
                                                    <button
                                                        class={if *file_scope == "all" { "seg-btn active" } else { "seg-btn" }}
                                                        onclick={{
                                                            let s = file_scope.clone();
                                                            Callback::from(move |_| s.set("all"))
                                                        }}
                                                    >
                                                        { format!("Todo el Workspace ({})", all_files.len()) }
                                                    </button>
                                                </div>
                                            </div>
                                            <div class="row" style="gap: 8px;">
                                                <div class="search-wrap" style="width: 210px;">
                                                    <span class="search-icon">{ icon_search(12) }</span>
                                                    <input
                                                        class="input input-sm"
                                                        type="text"
                                                        placeholder="Buscar archivo .sql…"
                                                        value={(*file_search).clone()}
                                                        oninput={{
                                                            let file_search = file_search.clone();
                                                            Callback::from(move |e: InputEvent| {
                                                                if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                                    file_search.set(el.value());
                                                                }
                                                            })
                                                        }}
                                                    />
                                                </div>
                                            </div>
                                        </div>

                                        { if *files_loading && filtered_files.is_empty() {
                                            html! {
                                                <div class="empty-state">
                                                    <div class="empty-state-title">{ "Cargando archivos SQL…" }</div>
                                                </div>
                                            }
                                        } else if filtered_files.is_empty() {
                                            html! {
                                                <div class="empty-state">
                                                    { icon_worksheet(22) }
                                                    <div class="empty-state-title">
                                                        { if *file_scope == "location" {
                                                            "No hay archivos SQL en esta ubicación"
                                                        } else {
                                                            "No hay archivos que coincidan con tu búsqueda"
                                                        } }
                                                    </div>
                                                    <div class="empty-state-desc">
                                                        { "Crea un archivo .sql aquí o mueve un archivo existente desde otra carpeta o desde la raíz." }
                                                    </div>
                                                    <button class="btn btn-sm btn-primary" onclick={open_create_file.clone()}>
                                                        { icon_plus(12) }
                                                        <span>{ "Crear archivo SQL" }</span>
                                                    </button>
                                                </div>
                                            }
                                        } else {
                                            html! {
                                                <div style="overflow-x: auto;">
                                                    <table class="simple-table">
                                                        <thead>
                                                            <tr>
                                                                <th>{ "Archivo SQL" }</th>
                                                                <th>{ "Ubicación" }</th>
                                                                <th>{ "Creado" }</th>
                                                                <th>{ "Última modificación" }</th>
                                                                <th style="text-align: right;">{ "Acciones" }</th>
                                                            </tr>
                                                        </thead>
                                                        <tbody>
                                                            { for filtered_files.into_iter().map(|f| {
                                                                let is_sel = selected_file
                                                                    .as_ref()
                                                                    .map(|sf| sf.id == f.id)
                                                                    .unwrap_or(false);
                                                                let fid = f.id;
                                                                let wsid = f.workspace_id;
                                                                let loc_label = folder_path_label(&folders, f.folder_id);

                                                                let inspect_cb = {
                                                                    let cb = select_and_load_file.clone();
                                                                    Callback::from(move |_| cb.emit((wsid, fid)))
                                                                };

                                                                let open_editor_cb = {
                                                                    let ws_c = ws.clone();
                                                                    let on_open = props.on_open_workspace_file.clone();
                                                                    let on_notify = props.on_notify.clone();
                                                                    Callback::from(move |e: MouseEvent| {
                                                                        e.stop_propagation();
                                                                        let ws_c = ws_c.clone();
                                                                        let on_open = on_open.clone();
                                                                        let on_notify = on_notify.clone();
                                                                        spawn_local(async move {
                                                                            match api::get_workspace_file(wsid, fid).await {
                                                                                Ok(full) => on_open.emit((ws_c, full)),
                                                                                Err(err) => on_notify.emit(format!("No se pudo abrir el archivo: {err}")),
                                                                            }
                                                                        });
                                                                    })
                                                                };

                                                                let open_move_cb = {
                                                                    let f_c = f.clone();
                                                                    let move_file_target = move_file_target.clone();
                                                                    let move_file_folder_id = move_file_folder_id.clone();
                                                                    let move_file_err = move_file_err.clone();
                                                                    Callback::from(move |e: MouseEvent| {
                                                                        e.stop_propagation();
                                                                        move_file_folder_id.set(f_c.folder_id);
                                                                        move_file_err.set(None);
                                                                        move_file_target.set(Some(f_c.clone()));
                                                                    })
                                                                };

                                                                let open_dup_cb = {
                                                                    let f_c = f.clone();
                                                                    let dup_target = dup_target.clone();
                                                                    let dup_name = dup_name.clone();
                                                                    let dup_err = dup_err.clone();
                                                                    Callback::from(move |e: MouseEvent| {
                                                                        e.stop_propagation();
                                                                        dup_name.set(String::new());
                                                                        dup_err.set(None);
                                                                        dup_target.set(Some(f_c.clone()));
                                                                    })
                                                                };

                                                                let open_del_cb = {
                                                                    let f_c = f.clone();
                                                                    let delete_target = delete_target.clone();
                                                                    let delete_err = delete_err.clone();
                                                                    Callback::from(move |e: MouseEvent| {
                                                                        e.stop_propagation();
                                                                        delete_err.set(None);
                                                                        delete_target.set(Some(f_c.clone()));
                                                                    })
                                                                };

                                                                html! {
                                                                    <tr
                                                                        class={if is_sel { "ws-file-row active" } else { "ws-file-row" }}
                                                                        style="cursor: pointer;"
                                                                        onclick={inspect_cb}
                                                                    >
                                                                        <td>
                                                                            <div class="row" style="gap: 8px;">
                                                                                <span style="color: var(--brand); display: flex;">{ icon_worksheet(14) }</span>
                                                                                <span class="mono" style="font-weight: 600; font-size: 12px;">{ &f.name }</span>
                                                                                <span class="muted mono" style="font-size: 10.5px;">{ format!("#{}", f.id) }</span>
                                                                            </div>
                                                                        </td>
                                                                        <td>
                                                                            <span class="badge" style="font-size: 10.5px;">
                                                                                { icon_folder(10) }
                                                                                <span>{ loc_label }</span>
                                                                            </span>
                                                                        </td>
                                                                        <td class="mono muted" style="font-size: 11px; white-space: nowrap;">{ &f.created_at }</td>
                                                                        <td class="mono" style="font-size: 11px; white-space: nowrap; color: var(--text-secondary);">{ &f.updated_at }</td>
                                                                        <td style="text-align: right; white-space: nowrap;">
                                                                            <div class="row" style="justify-content: flex-end; gap: 6px;">
                                                                                <button
                                                                                    class="btn btn-sm btn-primary"
                                                                                    title="Abrir archivo en el SQL Editor"
                                                                                    onclick={open_editor_cb}
                                                                                >
                                                                                    { icon_play(10) }
                                                                                    <span>{ "Abrir" }</span>
                                                                                </button>
                                                                                <button
                                                                                    class="btn btn-sm"
                                                                                    title="Mover archivo a carpeta o raíz"
                                                                                    onclick={open_move_cb}
                                                                                >
                                                                                    { icon_arrow_right(11) }
                                                                                    <span>{ "Mover" }</span>
                                                                                </button>
                                                                                <button
                                                                                    class="btn btn-sm"
                                                                                    title="Duplicar archivo SQL"
                                                                                    onclick={open_dup_cb}
                                                                                >
                                                                                    { icon_copy(11) }
                                                                                    <span>{ "Duplicar" }</span>
                                                                                </button>
                                                                                <button
                                                                                    class="icon-btn"
                                                                                    title="Eliminar archivo SQL"
                                                                                    onclick={open_del_cb}
                                                                                >
                                                                                    { icon_trash(13) }
                                                                                </button>
                                                                            </div>
                                                                        </td>
                                                                    </tr>
                                                                }
                                                            }) }
                                                        </tbody>
                                                    </table>
                                                </div>
                                            }
                                        } }
                                    </div>

                                    { if *loading_file {
                                        html! {
                                            <div class="card">
                                                <div class="card-body muted" style="font-size: 12px;">
                                                    { "Cargando contenido del archivo SQL…" }
                                                </div>
                                            </div>
                                        }
                                    } else if let Some(file) = (*selected_file).clone() {
                                        let file_for_editor = file.clone();
                                        let ws_for_editor = ws.clone();
                                        let file_loc = folder_path_label(&folders, file.folder_id);
                                        let file_summary_for_move = WorkspaceFileSummary {
                                            id: file.id,
                                            workspace_id: file.workspace_id,
                                            folder_id: file.folder_id,
                                            name: file.name.clone(),
                                            created_at: file.created_at.clone(),
                                            updated_at: file.updated_at.clone(),
                                        };
                                        html! {
                                            <form class="card" onsubmit={on_save_inspector}>
                                                <div class="card-header">
                                                    <div class="row" style="gap: 8px; min-width: 0;">
                                                        <span class="card-title">
                                                            { icon_worksheet(14) }
                                                            <span class="mono">{ &file.name }</span>
                                                        </span>
                                                        <span class="badge">
                                                            { icon_folder(10) }
                                                            <span>{ file_loc }</span>
                                                        </span>
                                                    </div>
                                                    <div class="row" style="gap: 6px;">
                                                        <button
                                                            type="button"
                                                            class="btn btn-sm"
                                                            onclick={{
                                                                let move_file_target = move_file_target.clone();
                                                                let move_file_folder_id = move_file_folder_id.clone();
                                                                let move_file_err = move_file_err.clone();
                                                                let fs = file_summary_for_move.clone();
                                                                Callback::from(move |_| {
                                                                    move_file_folder_id.set(fs.folder_id);
                                                                    move_file_err.set(None);
                                                                    move_file_target.set(Some(fs.clone()));
                                                                })
                                                            }}
                                                        >
                                                            { icon_arrow_right(11) }
                                                            <span>{ "Mover" }</span>
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="btn btn-sm"
                                                            onclick={{
                                                                let sql_c = (*edit_content).clone();
                                                                let on_notify = props.on_notify.clone();
                                                                Callback::from(move |_| {
                                                                    copy_text_to_clipboard(&sql_c);
                                                                    on_notify.emit("SQL copiado al portapapeles.".to_string());
                                                                })
                                                            }}
                                                        >
                                                            { icon_copy(12) }
                                                            <span>{ "Copiar" }</span>
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="btn btn-sm btn-primary"
                                                            onclick={{
                                                                let on_open = props.on_open_workspace_file.clone();
                                                                Callback::from(move |_| on_open.emit((ws_for_editor.clone(), file_for_editor.clone())))
                                                            }}
                                                        >
                                                            { icon_play(10) }
                                                            <span>{ "Ejecutar en SQL Editor" }</span>
                                                        </button>
                                                    </div>
                                                </div>

                                                <div class="card-body stack" style="gap: 12px;">
                                                    { if let Some(err) = (*inspector_err).as_ref() {
                                                        html! {
                                                            <div class="alert alert-err">
                                                                { icon_alert(14) }
                                                                <span>{ err }</span>
                                                            </div>
                                                        }
                                                    } else { html! {} } }

                                                    <div class="row-wrap" style="gap: 12px; align-items: flex-end;">
                                                        <div style="flex: 1; min-width: 220px;">
                                                            <label class="field-label">{ "Nombre del archivo (único en todo el Workspace)" }</label>
                                                            <input
                                                                class="input input-full mono"
                                                                type="text"
                                                                required=true
                                                                value={(*edit_name).clone()}
                                                                oninput={{
                                                                    let edit_name = edit_name.clone();
                                                                    Callback::from(move |e: InputEvent| {
                                                                        if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                                            edit_name.set(el.value());
                                                                        }
                                                                    })
                                                                }}
                                                            />
                                                        </div>
                                                        <div class="row-wrap muted mono" style="gap: 12px; font-size: 11px; padding-bottom: 6px;">
                                                            <span>{ format!("Creado: {}", file.created_at) }</span>
                                                            <span>{ format!("Modificado: {}", file.updated_at) }</span>
                                                        </div>
                                                    </div>

                                                    <div>
                                                        <label class="field-label">{ "Contenido SQL (se guarda sin ejecutar; para ejecutar usa SQL Editor)" }</label>
                                                        <textarea
                                                            class="textarea mono"
                                                            rows="7"
                                                            spellcheck="false"
                                                            value={(*edit_content).clone()}
                                                            oninput={{
                                                                let edit_content = edit_content.clone();
                                                                Callback::from(move |e: InputEvent| {
                                                                    if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() {
                                                                        edit_content.set(el.value());
                                                                    }
                                                                })
                                                            }}
                                                        />
                                                    </div>

                                                    <div class="row-between">
                                                        <span class="muted" style="font-size: 11px;">
                                                            { "Las consultas mantienen la restricción de solo lectura (SELECT / WITH) en /api/query/execute." }
                                                        </span>
                                                        <button type="submit" class="btn btn-primary" disabled={*saving_file}>
                                                            { icon_save(13) }
                                                            <span>{ if *saving_file { "Guardando…" } else { "Guardar cambios" } }</span>
                                                        </button>
                                                    </div>
                                                </div>
                                            </form>
                                        }
                                    } else { html! {} } }
                                </div>
                            </div>
                        </>
                    }
                } else {
                    html! {
                        <div class="page-scroll">
                            <div class="page-container">
                                <div class="card">
                                    <div class="empty-state" style="padding: 48px 20px;">
                                        { icon_folder(26) }
                                        <div class="empty-state-title">{ "Crea tu primer Workspace personal" }</div>
                                        <div class="empty-state-desc">
                                            { "Organiza tus carpetas anidadas y consultas .sql en SQLite, igual que en Snowflake Workspaces." }
                                        </div>
                                        <button class="btn btn-primary" onclick={open_create_ws.clone()}>
                                            { icon_plus(13) }
                                            <span>{ "Crear Workspace" }</span>
                                        </button>
                                    </div>
                                </div>
                            </div>
                        </div>
                    }
                } }
            </section>

            { if *create_ws_open {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let open = create_ws_open.clone();
                            Callback::from(move |_| open.set(false))
                        }}
                    >
                        <form
                            class="modal-card"
                            onsubmit={on_submit_create_ws}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_folder(15) }
                                    <span>{ "Nuevo Workspace" }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let open = create_ws_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*create_ws_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div>
                                <label class="field-label">{ "Nombre del Workspace" }</label>
                                <input
                                    class="input input-full"
                                    type="text"
                                    required=true
                                    placeholder="Ej. My Workspace"
                                    value={(*new_ws_name).clone()}
                                    oninput={{
                                        let s = new_ws_name.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                s.set(el.value());
                                            }
                                        })
                                    }}
                                />
                            </div>

                            <div>
                                <label class="field-label">{ "Descripción (opcional)" }</label>
                                <textarea
                                    class="textarea"
                                    rows="2"
                                    placeholder="Ej. Consultas personales de ventas e inventario"
                                    value={(*new_ws_desc).clone()}
                                    oninput={{
                                        let s = new_ws_desc.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() {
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
                                        let open = create_ws_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*creating_ws}>
                                    { if *creating_ws { "Creando…" } else { "Crear Workspace" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }

            { if *create_folder_open {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let open = create_folder_open.clone();
                            Callback::from(move |_| open.set(false))
                        }}
                    >
                        <form
                            class="modal-card"
                            onsubmit={on_submit_create_folder}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_folder_plus(15) }
                                    <span>{ "Nueva carpeta en Workspace" }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let open = create_folder_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*create_folder_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div>
                                <label class="field-label">{ "Nombre de la carpeta" }</label>
                                <input
                                    class="input input-full"
                                    type="text"
                                    required=true
                                    placeholder="Ej. reportes"
                                    value={(*new_folder_name).clone()}
                                    oninput={{
                                        let s = new_folder_name.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                s.set(el.value());
                                            }
                                        })
                                    }}
                                />
                            </div>

                            <div>
                                <label class="field-label">{ "Carpeta padre (ubicación)" }</label>
                                <select
                                    class="select input-full"
                                    value={new_folder_parent_id.map(|id| id.to_string()).unwrap_or_default()}
                                    onchange={{
                                        let target = new_folder_parent_id.clone();
                                        Callback::from(move |e: Event| {
                                            if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                target.set(parse_optional_folder_select(&el.value()));
                                            }
                                        })
                                    }}
                                >
                                    <option value="">{ "Raíz del Workspace" }</option>
                                    { for flat_folders.iter().map(|item| {
                                        html! {
                                            <option value={item.folder.id.to_string()}>{ &item.path_label }</option>
                                        }
                                    }) }
                                </select>
                            </div>

                            <div class="row" style="justify-content: flex-end; gap: 8px;">
                                <button
                                    type="button"
                                    class="btn"
                                    onclick={{
                                        let open = create_folder_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*creating_folder}>
                                    { if *creating_folder { "Creando…" } else { "Crear carpeta" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }

            { if let Some(target) = (*rename_folder_target).as_ref() {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let t = rename_folder_target.clone();
                            Callback::from(move |_| t.set(None))
                        }}
                    >
                        <form
                            class="modal-card"
                            style="width: 440px;"
                            onsubmit={on_submit_rename_folder}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_edit(14) }
                                    <span>{ format!("Renombrar '{}'", target.name) }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let t = rename_folder_target.clone();
                                        Callback::from(move |_| t.set(None))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*rename_folder_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div>
                                <label class="field-label">{ "Nuevo nombre de carpeta" }</label>
                                <input
                                    class="input input-full"
                                    type="text"
                                    required=true
                                    value={(*rename_folder_val).clone()}
                                    oninput={{
                                        let s = rename_folder_val.clone();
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
                                        let t = rename_folder_target.clone();
                                        Callback::from(move |_| t.set(None))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*renaming_folder}>
                                    { if *renaming_folder { "Guardando…" } else { "Renombrar" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }

            { if let Some(target) = (*move_folder_target).as_ref() {
                let forbidden = {
                    let mut set = folder_descendant_ids(&folders, target.id);
                    set.insert(target.id);
                    set
                };
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let t = move_folder_target.clone();
                            Callback::from(move |_| t.set(None))
                        }}
                    >
                        <form
                            class="modal-card"
                            style="width: 460px;"
                            onsubmit={on_submit_move_folder}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_arrow_right(14) }
                                    <span>{ format!("Mover carpeta '{}'", target.name) }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let t = move_folder_target.clone();
                                        Callback::from(move |_| t.set(None))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*move_folder_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div>
                                <label class="field-label">{ "Nueva carpeta destino" }</label>
                                <select
                                    class="select input-full"
                                    value={move_folder_parent_id.map(|id| id.to_string()).unwrap_or_default()}
                                    onchange={{
                                        let p = move_folder_parent_id.clone();
                                        Callback::from(move |e: Event| {
                                            if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                p.set(parse_optional_folder_select(&el.value()));
                                            }
                                        })
                                    }}
                                >
                                    <option value="">{ "Raíz del Workspace" }</option>
                                    { for flat_folders.iter().filter(|item| !forbidden.contains(&item.folder.id)).map(|item| {
                                        html! {
                                            <option value={item.folder.id.to_string()}>{ &item.path_label }</option>
                                        }
                                    }) }
                                </select>
                                <div class="field-hint">
                                    { "No se puede mover una carpeta dentro de sí misma ni dentro de sus subcarpetas." }
                                </div>
                            </div>

                            <div class="row" style="justify-content: flex-end; gap: 8px;">
                                <button
                                    type="button"
                                    class="btn"
                                    onclick={{
                                        let t = move_folder_target.clone();
                                        Callback::from(move |_| t.set(None))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*moving_folder}>
                                    { if *moving_folder { "Moviendo…" } else { "Mover carpeta" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }

            { if let Some(target) = (*delete_folder_target).as_ref() {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let t = delete_folder_target.clone();
                            Callback::from(move |_| t.set(None))
                        }}
                    >
                        <div
                            class="modal-card"
                            style="width: 440px;"
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_trash(14) }
                                    <span>{ "Eliminar carpeta" }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let t = delete_folder_target.clone();
                                        Callback::from(move |_| t.set(None))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*delete_folder_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div style="font-size: 13px; color: var(--text-secondary);">
                                { format!("¿Seguro que deseas eliminar la carpeta '{}'? Solo se pueden eliminar carpetas vacías (sin subcarpetas ni archivos).", target.name) }
                            </div>

                            <div class="row" style="justify-content: flex-end; gap: 8px;">
                                <button
                                    type="button"
                                    class="btn"
                                    onclick={{
                                        let t = delete_folder_target.clone();
                                        Callback::from(move |_| t.set(None))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button
                                    type="button"
                                    class="btn btn-danger"
                                    disabled={*deleting_folder}
                                    onclick={on_confirm_delete_folder}
                                >
                                    { if *deleting_folder { "Eliminando…" } else { "Eliminar carpeta" } }
                                </button>
                            </div>
                        </div>
                    </div>
                }
            } else { html! {} } }

            { if *create_file_open {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let open = create_file_open.clone();
                            Callback::from(move |_| open.set(false))
                        }}
                    >
                        <form
                            class="modal-card"
                            onsubmit={on_submit_create_file}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_worksheet(15) }
                                    <span>{ "Nuevo archivo SQL" }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let open = create_file_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*create_file_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div>
                                <label class="field-label">{ "Nombre del archivo (.sql)" }</label>
                                <input
                                    class="input input-full mono"
                                    type="text"
                                    required=true
                                    placeholder="Ej. ventas_resumen.sql"
                                    value={(*new_file_name).clone()}
                                    oninput={{
                                        let s = new_file_name.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                s.set(el.value());
                                            }
                                        })
                                    }}
                                />
                            </div>

                            <div>
                                <label class="field-label">{ "Carpeta destino (opcional)" }</label>
                                <select
                                    class="select input-full"
                                    value={new_file_folder_id.map(|id| id.to_string()).unwrap_or_default()}
                                    onchange={{
                                        let f = new_file_folder_id.clone();
                                        Callback::from(move |e: Event| {
                                            if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                f.set(parse_optional_folder_select(&el.value()));
                                            }
                                        })
                                    }}
                                >
                                    <option value="">{ "Raíz del Workspace" }</option>
                                    { for flat_folders.iter().map(|item| {
                                        html! {
                                            <option value={item.folder.id.to_string()}>{ &item.path_label }</option>
                                        }
                                    }) }
                                </select>
                            </div>

                            <div>
                                <label class="field-label">{ "Contenido SQL inicial" }</label>
                                <textarea
                                    class="textarea mono"
                                    rows="6"
                                    spellcheck="false"
                                    value={(*new_file_content).clone()}
                                    oninput={{
                                        let s = new_file_content.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlTextAreaElement>() {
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
                                        let open = create_file_open.clone();
                                        Callback::from(move |_| open.set(false))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*creating_file}>
                                    { if *creating_file { "Guardando…" } else { "Crear archivo" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }

            { if let Some(target) = (*move_file_target).as_ref() {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let t = move_file_target.clone();
                            Callback::from(move |_| t.set(None))
                        }}
                    >
                        <form
                            class="modal-card"
                            style="width: 460px;"
                            onsubmit={on_submit_move_file}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_arrow_right(14) }
                                    <span>{ format!("Mover '{}'", target.name) }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let t = move_file_target.clone();
                                        Callback::from(move |_| t.set(None))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*move_file_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div>
                                <label class="field-label">{ "Carpeta destino" }</label>
                                <select
                                    class="select input-full"
                                    value={move_file_folder_id.map(|id| id.to_string()).unwrap_or_default()}
                                    onchange={{
                                        let f = move_file_folder_id.clone();
                                        Callback::from(move |e: Event| {
                                            if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                                f.set(parse_optional_folder_select(&el.value()));
                                            }
                                        })
                                    }}
                                >
                                    <option value="">{ "Raíz del Workspace" }</option>
                                    { for flat_folders.iter().map(|item| {
                                        html! {
                                            <option value={item.folder.id.to_string()}>{ &item.path_label }</option>
                                        }
                                    }) }
                                </select>
                                <div class="field-hint">
                                    { "Mover un archivo conserva intactos su nombre, texto SQL y fechas." }
                                </div>
                            </div>

                            <div class="row" style="justify-content: flex-end; gap: 8px;">
                                <button
                                    type="button"
                                    class="btn"
                                    onclick={{
                                        let t = move_file_target.clone();
                                        Callback::from(move |_| t.set(None))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*moving_file}>
                                    { if *moving_file { "Moviendo…" } else { "Mover archivo" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }

            { if let Some(target) = (*dup_target).as_ref() {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let dup_target = dup_target.clone();
                            Callback::from(move |_| dup_target.set(None))
                        }}
                    >
                        <form
                            class="modal-card"
                            onsubmit={on_submit_duplicate}
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_copy(15) }
                                    <span>{ format!("Duplicar '{}'", target.name) }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let dup_target = dup_target.clone();
                                        Callback::from(move |_| dup_target.set(None))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*dup_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div>
                                <label class="field-label">{ "Nombre de la copia (opcional)" }</label>
                                <input
                                    class="input input-full mono"
                                    type="text"
                                    placeholder="Déjalo vacío para generar (copy).sql automáticamente"
                                    value={(*dup_name).clone()}
                                    oninput={{
                                        let dup_name = dup_name.clone();
                                        Callback::from(move |e: InputEvent| {
                                            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                dup_name.set(el.value());
                                            }
                                        })
                                    }}
                                />
                                <div class="field-hint">
                                    { "Si lo dejas vacío, el backend asignará el siguiente nombre disponible como nombre (copy).sql." }
                                </div>
                            </div>

                            <div class="row" style="justify-content: flex-end; gap: 8px;">
                                <button
                                    type="button"
                                    class="btn"
                                    onclick={{
                                        let dup_target = dup_target.clone();
                                        Callback::from(move |_| dup_target.set(None))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button type="submit" class="btn btn-primary" disabled={*duplicating}>
                                    { if *duplicating { "Duplicando…" } else { "Duplicar archivo" } }
                                </button>
                            </div>
                        </form>
                    </div>
                }
            } else { html! {} } }

            { if let Some(target) = (*delete_target).as_ref() {
                html! {
                    <div
                        class="modal-backdrop"
                        onclick={{
                            let delete_target = delete_target.clone();
                            Callback::from(move |_| delete_target.set(None))
                        }}
                    >
                        <div
                            class="modal-card"
                            style="width: 420px;"
                            onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                        >
                            <div class="row-between">
                                <span class="card-title" style="font-size: 14px;">
                                    { icon_trash(15) }
                                    <span>{ "Eliminar archivo SQL" }</span>
                                </span>
                                <button
                                    type="button"
                                    class="icon-btn"
                                    onclick={{
                                        let delete_target = delete_target.clone();
                                        Callback::from(move |_| delete_target.set(None))
                                    }}
                                >
                                    { icon_close(14) }
                                </button>
                            </div>

                            { if let Some(err) = (*delete_err).as_ref() {
                                html! {
                                    <div class="alert alert-err">
                                        { icon_alert(14) }
                                        <span>{ err }</span>
                                    </div>
                                }
                            } else { html! {} } }

                            <div style="font-size: 13px; color: var(--text-secondary);">
                                { format!("¿Seguro que deseas eliminar '{}' de SQLite? Esta acción no se puede deshacer.", target.name) }
                            </div>

                            <div class="row" style="justify-content: flex-end; gap: 8px;">
                                <button
                                    type="button"
                                    class="btn"
                                    onclick={{
                                        let delete_target = delete_target.clone();
                                        Callback::from(move |_| delete_target.set(None))
                                    }}
                                >
                                    { "Cancelar" }
                                </button>
                                <button
                                    type="button"
                                    class="btn btn-danger"
                                    disabled={*deleting}
                                    onclick={on_confirm_delete}
                                >
                                    { if *deleting { "Eliminando…" } else { "Eliminar archivo" } }
                                </button>
                            </div>
                        </div>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}
