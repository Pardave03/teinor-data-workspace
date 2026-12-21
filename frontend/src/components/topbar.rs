use yew::prelude::*;

use crate::models::{NavSection, WorkTab};

#[derive(Properties, PartialEq)]
pub struct TopbarProps {
    pub workspace_mode: bool,
    pub active_section: NavSection,
    pub work_tabs: Vec<WorkTab>,
    pub active_work_tab_id: Option<String>,
    pub focus_mode: bool,
    pub on_select_tab: Callback<String>,
    pub on_close_tab: Callback<String>,
    pub on_open_workspace: Callback<()>,
    pub on_new_sql: Callback<()>,
    pub on_toggle_focus: Callback<()>,
}

#[function_component(Topbar)]
pub fn topbar(props: &TopbarProps) -> Html {
    let (group, title) = props.active_section.meta();

    html! {
        <header class="topbar">
            { if props.workspace_mode {
                html! {
                    <div class="work-tabs">
                        { for props.work_tabs.iter().map(|tab| {
                            let id = tab.id().to_string();
                            let active = props.active_work_tab_id.as_deref() == Some(tab.id());
                            let cls = if active { "work-tab active" } else { "work-tab" };
                            let select_cb = {
                                let cb = props.on_select_tab.clone();
                                let id_c = id.clone();
                                Callback::from(move |_| cb.emit(id_c.clone()))
                            };
                            let close_cb = {
                                let cb = props.on_close_tab.clone();
                                Callback::from(move |e: MouseEvent| {
                                    e.stop_propagation();
                                    cb.emit(id.clone());
                                })
                            };
                            let tag = match tab {
                                WorkTab::Sql { .. } => "SQL",
                                WorkTab::Table { .. } => "TBL",
                            };
                            html! {
                                <div class={cls} onclick={select_cb}>
                                    <span style="font-size: 9px; font-weight: 700; border: 1px solid currentColor; border-radius: 4px; padding: 1px 4px;">{ tag }</span>
                                    <span>{ tab.title() }</span>
                                    <button class="tab-close" title="Cerrar" onclick={close_cb}>{ "×" }</button>
                                </div>
                            }
                        }) }
                        <button class="icon-btn" style="margin-left: 6px;" title="Nuevo Worksheet SQL" onclick={props.on_new_sql.reform(|_| ())}>{ "+" }</button>
                    </div>
                }
            } else {
                html! {
                    <div class="breadcrumb">
                        <span class="breadcrumb-group">{ group }</span>
                        <span style="color: var(--text-muted);">{ "›" }</span>
                        <span class="breadcrumb-title">{ title }</span>
                    </div>
                }
            } }

            <div class="row-gap" style="flex-shrink: 0;">
                { if !props.workspace_mode && !props.work_tabs.is_empty() {
                    html! {
                        <button class="btn" onclick={props.on_open_workspace.reform(|_| ())}>
                            { format!("Abiertas ({})", props.work_tabs.len()) }
                        </button>
                    }
                } else { html! {} } }

                { if !props.workspace_mode {
                    html! {
                        <button class="btn btn-soft" onclick={props.on_new_sql.reform(|_| ())}>
                            { "+ SQL" }
                        </button>
                    }
                } else { html! {} } }

                <button class="btn" onclick={props.on_toggle_focus.reform(|_| ())}>
                    { if props.focus_mode { "Salir Focus" } else { "Focus" } }
                </button>
            </div>
        </header>
    }
}
