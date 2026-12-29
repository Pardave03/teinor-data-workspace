use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::components::icons::{
    icon_bars, icon_bookmark, icon_clock, icon_close, icon_database, icon_flow, icon_focus,
    icon_folder, icon_home, icon_plus, icon_refresh, icon_table, icon_upload,
};
use crate::models::{AppTab, WorksheetTab};

#[derive(Properties, PartialEq)]
pub struct TopbarProps {
    pub open_tabs: Vec<AppTab>,
    pub active_tab: AppTab,
    pub worksheets: Vec<WorksheetTab>,
    pub panel_open: bool,
    pub db_loading: bool,
    pub on_select_tab: Callback<AppTab>,
    pub on_close_tab: Callback<AppTab>,
    pub on_rename_worksheet: Callback<(String, String)>,
    pub on_new_worksheet: Callback<()>,
    pub on_toggle_panel: Callback<()>,
    pub on_refresh_all: Callback<()>,
}

#[function_component(Topbar)]
pub fn topbar(props: &TopbarProps) -> Html {
    let editing_id = use_state(|| None::<String>);
    let editing_val = use_state(String::new);

    html! {
        <header class="tabs" role="tablist" aria-label="Pestañas abiertas">
            <div class="tabs-scroll">
                { for props.open_tabs.iter().map(|tab| {
                    let is_active = *tab == props.active_tab;
                    let tab_c = tab.clone();
                    let select_cb = {
                        let cb = props.on_select_tab.clone();
                        Callback::from(move |_| cb.emit(tab_c.clone()))
                    };
                    let tab_close = tab.clone();
                    let close_cb = {
                        let cb = props.on_close_tab.clone();
                        Callback::from(move |e: MouseEvent| {
                            e.stop_propagation();
                            cb.emit(tab_close.clone());
                        })
                    };

                    let (label_html, can_close, ws_edit_info) = match tab {
                        AppTab::Home => (
                            html! { <>{ icon_home(14) }<span>{ "Inicio" }</span></> },
                            false,
                            None,
                        ),
                        AppTab::History => (
                            html! { <>{ icon_clock(14) }<span>{ "Historial" }</span></> },
                            true,
                            None,
                        ),
                        AppTab::SavedQueries => (
                            html! { <>{ icon_bookmark(14) }<span>{ "Guardadas" }</span></> },
                            true,
                            None,
                        ),
                        AppTab::Templates => (
                            html! { <>{ icon_folder(14) }<span>{ "Templates" }</span></> },
                            true,
                            None,
                        ),
                        AppTab::Upload => (
                            html! { <>{ icon_upload(14) }<span>{ "Subir CSV" }</span></> },
                            true,
                            None,
                        ),
                        AppTab::Pipelines => (
                            html! { <>{ icon_flow(14) }<span>{ "Pipelines" }</span></> },
                            true,
                            None,
                        ),
                        AppTab::Dashboards => (
                            html! { <>{ icon_bars(14) }<span>{ "Dashboards" }</span></> },
                            true,
                            None,
                        ),
                        AppTab::Workspaces => (
                            html! { <>{ icon_folder(14) }<span>{ "Workspaces" }</span></> },
                            true,
                            None,
                        ),
                        AppTab::Databases => (
                            html! { <>{ icon_database(14) }<span>{ "Bases de datos" }</span></> },
                            true,
                            None,
                        ),
                        AppTab::Table(_schema, table) => (
                            html! { <>{ icon_table(14) }<span class="truncate" style="max-width: 150px;">{ table }</span></> },
                            true,
                            None,
                        ),
                        AppTab::Worksheet(id) => {
                            let title = props
                                .worksheets
                                .iter()
                                .find(|w| w.id == *id)
                                .map(|w| w.title.clone())
                                .unwrap_or_else(|| "Untitled.sql".to_string());
                            let is_editing = editing_id.as_deref() == Some(id.as_str());
                            let content = if is_editing {
                                let id_commit = id.clone();
                                let editing_id_c = editing_id.clone();
                                let editing_val_c = editing_val.clone();
                                let rename_cb = props.on_rename_worksheet.clone();

                                let id_key = id.clone();
                                let editing_id_k = editing_id.clone();
                                let editing_val_k = editing_val.clone();
                                let rename_k = props.on_rename_worksheet.clone();

                                html! {
                                    <>
                                        <span class="sq">{ "SQL" }</span>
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
                                            onkeydown={Callback::from(move |e: KeyboardEvent| {
                                                if e.key() == "Enter" {
                                                    e.prevent_default();
                                                    let t = editing_val_k.trim().to_string();
                                                    if !t.is_empty() {
                                                        rename_k.emit((id_key.clone(), t));
                                                    }
                                                    editing_id_k.set(None);
                                                } else if e.key() == "Escape" {
                                                    editing_id_k.set(None);
                                                }
                                            })}
                                            onblur={Callback::from(move |_| {
                                                let t = editing_val_c.trim().to_string();
                                                if !t.is_empty() {
                                                    rename_cb.emit((id_commit.clone(), t));
                                                }
                                                editing_id_c.set(None);
                                            })}
                                        />
                                    </>
                                }
                            } else {
                                html! {
                                    <>
                                        <span class="sq">{ "SQL" }</span>
                                        <span class="truncate" style="max-width: 150px;">{ &title }</span>
                                    </>
                                }
                            };
                            (content, true, Some((id.clone(), title)))
                        }
                    };

                    let on_dbl = ws_edit_info.map(|(id_c, title_c)| {
                        let editing_id = editing_id.clone();
                        let editing_val = editing_val.clone();
                        Callback::from(move |e: MouseEvent| {
                            e.stop_propagation();
                            editing_id.set(Some(id_c.clone()));
                            editing_val.set(title_c.clone());
                        })
                    });

                    let is_ws = matches!(tab, AppTab::Worksheet(_));
                    html! {
                        <div
                            key={tab.key()}
                            class={if is_active { "tab on" } else { "tab" }}
                            role="tab"
                            aria-selected={is_active.to_string()}
                            onclick={select_cb}
                            ondblclick={on_dbl}
                            title={if is_ws { "Doble click para renombrar" } else { "" }}
                        >
                            { label_html }
                            { if can_close {
                                html! {
                                    <span class="x" title="Cerrar pestaña" onclick={close_cb}>
                                        { icon_close(13) }
                                    </span>
                                }
                            } else { html! {} } }
                        </div>
                    }
                }) }
            </div>

            <button
                class="g tab-add"
                title="Nuevo archivo SQL"
                onclick={props.on_new_worksheet.reform(|_| ())}
            >
                { icon_plus(15) }
            </button>

            <div class="tabs-actions">
                <button
                    class="g"
                    title="Actualizar datos y conexión"
                    disabled={props.db_loading}
                    onclick={props.on_refresh_all.reform(|_| ())}
                >
                    { icon_refresh(14) }
                </button>
                <button
                    class={if !props.panel_open { "g tab-focus on" } else { "g tab-focus" }}
                    title={if props.panel_open { "Ocultar panel lateral (modo enfoque)" } else { "Mostrar panel lateral" }}
                    onclick={props.on_toggle_panel.reform(|_| ())}
                >
                    { icon_focus(14) }
                    <span>{ "Enfoque" }</span>
                </button>
            </div>
        </header>
    }
}
