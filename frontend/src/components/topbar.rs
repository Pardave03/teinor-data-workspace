use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::components::icons::{
    icon_chevron_right, icon_close, icon_folder, icon_plus, icon_refresh, icon_worksheet,
};
use crate::models::{NavSection, WorksheetTab};

#[derive(Properties, PartialEq)]
pub struct TopbarProps {
    pub active_nav: NavSection,
    pub worksheets: Vec<WorksheetTab>,
    pub active_worksheet_id: String,
    pub on_select_worksheet: Callback<String>,
    pub on_close_worksheet: Callback<String>,
    pub on_rename_worksheet: Callback<(String, String)>,
    pub on_new_worksheet: Callback<()>,
    pub on_refresh_all: Callback<()>,
    pub db_loading: bool,
}

#[function_component(Topbar)]
pub fn topbar(props: &TopbarProps) -> Html {
    let editing_id = use_state(|| None::<String>);
    let editing_val = use_state(String::new);

    let is_worksheets = props.active_nav == NavSection::Worksheets;
    let (group, title) = props.active_nav.meta();
    let can_close = props.worksheets.len() > 1;

    html! {
        <header class={if is_worksheets { "topbar tabs-mode" } else { "topbar" }}>
            { if is_worksheets {
                html! {
                    <>
                        <div class="ws-tabs" role="tablist" aria-label="Hojas de consulta SQL">
                            { for props.worksheets.iter().map(|tab| {
                                let id = tab.id.clone();
                                let active = tab.id == props.active_worksheet_id;
                                let is_editing = editing_id.as_deref() == Some(tab.id.as_str());
                                let cls = if active { "ws-tab active" } else { "ws-tab" };

                                let select_cb = {
                                    let cb = props.on_select_worksheet.clone();
                                    let id_c = id.clone();
                                    Callback::from(move |_| cb.emit(id_c.clone()))
                                };

                                let start_rename = {
                                    let editing_id = editing_id.clone();
                                    let editing_val = editing_val.clone();
                                    let id_c = id.clone();
                                    let cur_title = tab.title.clone();
                                    Callback::from(move |e: MouseEvent| {
                                        e.stop_propagation();
                                        editing_id.set(Some(id_c.clone()));
                                        editing_val.set(cur_title.clone());
                                    })
                                };

                                let commit_rename = {
                                    let editing_id = editing_id.clone();
                                    let editing_val = editing_val.clone();
                                    let cb = props.on_rename_worksheet.clone();
                                    let id_c = id.clone();
                                    Callback::from(move |_| {
                                        let trimmed = editing_val.trim().to_string();
                                        if !trimmed.is_empty() {
                                            cb.emit((id_c.clone(), trimmed));
                                        }
                                        editing_id.set(None);
                                    })
                                };

                                let on_key = {
                                    let editing_id = editing_id.clone();
                                    let editing_val = editing_val.clone();
                                    let cb = props.on_rename_worksheet.clone();
                                    let id_c = id.clone();
                                    Callback::from(move |e: KeyboardEvent| {
                                        if e.key() == "Enter" {
                                            e.prevent_default();
                                            let trimmed = editing_val.trim().to_string();
                                            if !trimmed.is_empty() {
                                                cb.emit((id_c.clone(), trimmed));
                                            }
                                            editing_id.set(None);
                                        } else if e.key() == "Escape" {
                                            editing_id.set(None);
                                        }
                                    })
                                };

                                let close_cb = {
                                    let cb = props.on_close_worksheet.clone();
                                    let id_c = id.clone();
                                    Callback::from(move |e: MouseEvent| {
                                        e.stop_propagation();
                                        cb.emit(id_c.clone());
                                    })
                                };

                                let linked_title = tab.workspace_link.as_ref().map(|l| {
                                    format!(
                                        "Workspace: {} / {} (Creado: {} · Modificado: {})",
                                        l.workspace_name, l.file_name, l.created_at, l.updated_at
                                    )
                                });

                                html! {
                                    <div
                                        class={cls}
                                        role="tab"
                                        aria-selected={active.to_string()}
                                        onclick={select_cb}
                                        ondblclick={start_rename}
                                        title={linked_title.unwrap_or_else(|| "Doble click para renombrar".to_string())}
                                    >
                                        <span class="ws-tab-icon">
                                            { if tab.workspace_link.is_some() { icon_folder(13) } else { icon_worksheet(13) } }
                                        </span>
                                        { if is_editing {
                                            html! {
                                                <input
                                                    class="ws-tab-input"
                                                    type="text"
                                                    value={(*editing_val).clone()}
                                                    onclick={Callback::from(|e: MouseEvent| e.stop_propagation())}
                                                    oninput={{
                                                        let editing_val = editing_val.clone();
                                                        Callback::from(move |e: InputEvent| {
                                                            if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                                                editing_val.set(el.value());
                                                            }
                                                        })
                                                    }}
                                                    onkeydown={on_key}
                                                    onblur={Callback::from(move |_| commit_rename.emit(()))}
                                                />
                                            }
                                        } else {
                                            html! { <span class="truncate" style="max-width: 140px;">{ &tab.title }</span> }
                                        } }
                                        { if can_close {
                                            html! {
                                                <button class="ws-tab-close" title="Cerrar pestaña" onclick={close_cb}>
                                                    { icon_close(12) }
                                                </button>
                                            }
                                        } else { html! {} } }
                                    </div>
                                }
                            }) }
                            <button
                                class="ws-tab-add"
                                title="Nuevo SQL Worksheet"
                                onclick={props.on_new_worksheet.reform(|_| ())}
                            >
                                { icon_plus(15) }
                            </button>
                        </div>

                        <div class="row" style="flex-shrink: 0; gap: 4px;">
                            <button
                                class="icon-btn"
                                title="Actualizar esquema"
                                disabled={props.db_loading}
                                onclick={props.on_refresh_all.reform(|_| ())}
                            >
                                { icon_refresh(14) }
                            </button>
                        </div>
                    </>
                }
            } else {
                html! {
                    <>
                        <div class="breadcrumb">
                            <span class="breadcrumb-group">{ group }</span>
                            <span class="breadcrumb-sep">{ icon_chevron_right(13) }</span>
                            <span class="breadcrumb-title">{ title }</span>
                        </div>
                        <div class="row" style="flex-shrink: 0; gap: 6px;">
                            <button
                                class="icon-btn"
                                title="Actualizar datos y conexión"
                                disabled={props.db_loading}
                                onclick={props.on_refresh_all.reform(|_| ())}
                            >
                                { icon_refresh(14) }
                            </button>
                            <button
                                class="btn btn-sm"
                                onclick={props.on_new_worksheet.reform(|_| ())}
                            >
                                { icon_plus(12) }
                                <span>{ "SQL Worksheet" }</span>
                            </button>
                        </div>
                    </>
                }
            } }
        </header>
    }
}
