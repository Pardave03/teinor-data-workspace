use yew::prelude::*;

use crate::components::icons::{
    icon_dashboard, icon_database, icon_folder, icon_history, icon_home, icon_moon,
    icon_panel_left, icon_plus, icon_sun, icon_upload, icon_worksheet, teinor_logo,
};
use crate::models::{DatabaseTreeResponse, HealthResponse, NavSection};

#[derive(Properties, PartialEq)]
pub struct SidebarProps {
    pub active_nav: NavSection,
    pub collapsed: bool,
    pub dark_mode: bool,
    pub health: Option<HealthResponse>,
    pub db_tree: Option<DatabaseTreeResponse>,
    pub db_loading: bool,
    pub on_toggle_collapse: Callback<()>,
    pub on_toggle_theme: Callback<()>,
    pub on_refresh_all: Callback<()>,
    pub on_navigate: Callback<NavSection>,
    pub on_new_worksheet: Callback<()>,
}

#[function_component(Sidebar)]
pub fn sidebar(props: &SidebarProps) -> Html {
    let create_open = use_state(|| false);
    let total_tables = props
        .db_tree
        .as_ref()
        .map(DatabaseTreeResponse::total_tables)
        .unwrap_or(0);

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

    if props.collapsed {
        let items: [(NavSection, &str, Html); 7] = [
            (NavSection::Home, "Home", icon_home(17)),
            (NavSection::Workspaces, "Workspaces", icon_folder(17)),
            (NavSection::Worksheets, "Worksheets", icon_worksheet(17)),
            (NavSection::Dashboards, "Dashboards", icon_dashboard(17)),
            (NavSection::Databases, "Databases", icon_database(17)),
            (NavSection::Upload, "Add Data (CSV)", icon_upload(17)),
            (NavSection::History, "Query History", icon_history(17)),
        ];

        return html! {
            <aside class="sidebar collapsed">
                <div class="sidebar-brand">
                    <button
                        class="brand-trigger"
                        title="TEINOR Data Workspace"
                        onclick={props.on_navigate.reform(|_| NavSection::Home)}
                    >
                        { teinor_logo(26) }
                    </button>
                </div>

                <div class="rail-stack">
                    <button
                        class="rail-btn primary"
                        title="Nuevo SQL Worksheet"
                        onclick={props.on_new_worksheet.reform(|_| ())}
                    >
                        { icon_plus(16) }
                    </button>
                    { for items.into_iter().map(|(sec, title, ic)| {
                        let cls = if props.active_nav == sec { "rail-btn active" } else { "rail-btn" };
                        let cb = props.on_navigate.reform(move |_| sec);
                        html! {
                            <button class={cls} title={title} onclick={cb}>{ ic }</button>
                        }
                    }) }
                </div>

                <div class="sidebar-footer">
                    <button
                        class="rail-btn"
                        title={format!("SQLite: {db_name} (click para reconectar)")}
                        onclick={props.on_refresh_all.reform(|_| ())}
                    >
                        <span class={dot_cls} />
                    </button>
                    <button
                        class="rail-btn"
                        title={if props.dark_mode { "Cambiar a modo claro" } else { "Cambiar a modo oscuro" }}
                        onclick={props.on_toggle_theme.reform(|_| ())}
                    >
                        { if props.dark_mode { icon_sun(16) } else { icon_moon(16) } }
                    </button>
                    <button
                        class="rail-btn"
                        title="Expandir navegación"
                        onclick={props.on_toggle_collapse.reform(|_| ())}
                    >
                        { icon_panel_left(16) }
                    </button>
                </div>
            </aside>
        };
    }

    let nav_btn = |sec: NavSection, label: &'static str, icon: Html, count: Option<usize>| {
        let cls = if props.active_nav == sec {
            "nav-item active"
        } else {
            "nav-item"
        };
        let cb = props.on_navigate.reform(move |_| sec);
        html! {
            <button class={cls} onclick={cb}>
                { icon }
                <span class="nav-item-label">{ label }</span>
                { if let Some(n) = count {
                    html! { <span class="nav-count">{ n }</span> }
                } else { html! {} } }
            </button>
        }
    };

    html! {
        <aside class="sidebar">
            <div class="sidebar-brand">
                <button
                    class="brand-trigger"
                    onclick={props.on_navigate.reform(|_| NavSection::Home)}
                >
                    { teinor_logo(24) }
                    <span class="brand-text">
                        <span class="brand-title">{ "TEINOR" }</span>
                        <span class="brand-sub">{ "Data Workspace" }</span>
                    </span>
                </button>
                <button
                    class="icon-btn"
                    title="Colapsar menú"
                    onclick={props.on_toggle_collapse.reform(|_| ())}
                >
                    { icon_panel_left(15) }
                </button>
            </div>

            <div class="sidebar-cta-wrap">
                <button
                    class="sidebar-create-btn"
                    onclick={{
                        let create_open = create_open.clone();
                        Callback::from(move |_| create_open.set(!*create_open))
                    }}
                >
                    { icon_plus(14) }
                    <span>{ "Nuevo" }</span>
                </button>

                { if *create_open {
                    html! {
                        <>
                            <div
                                class="popover-backdrop"
                                onclick={{
                                    let create_open = create_open.clone();
                                    Callback::from(move |_| create_open.set(false))
                                }}
                            />
                            <div class="popover-menu">
                                <button
                                    class="popover-item"
                                    onclick={{
                                        let create_open = create_open.clone();
                                        let cb = props.on_new_worksheet.clone();
                                        Callback::from(move |_| {
                                            create_open.set(false);
                                            cb.emit(());
                                        })
                                    }}
                                >
                                    { icon_worksheet(15) }
                                    <span>{ "SQL Worksheet" }</span>
                                </button>
                                <button
                                    class="popover-item"
                                    onclick={{
                                        let create_open = create_open.clone();
                                        let cb = props.on_navigate.clone();
                                        Callback::from(move |_| {
                                            create_open.set(false);
                                            cb.emit(NavSection::Workspaces);
                                        })
                                    }}
                                >
                                    { icon_folder(15) }
                                    <span>{ "Workspaces / Archivos SQL" }</span>
                                </button>
                                <button
                                    class="popover-item"
                                    onclick={{
                                        let create_open = create_open.clone();
                                        let cb = props.on_navigate.clone();
                                        Callback::from(move |_| {
                                            create_open.set(false);
                                            cb.emit(NavSection::Upload);
                                        })
                                    }}
                                >
                                    { icon_upload(15) }
                                    <span>{ "Cargar datos (CSV)" }</span>
                                </button>
                            </div>
                        </>
                    }
                } else { html! {} } }
            </div>

            <nav class="sidebar-nav" aria-label="Navegación principal">
                <div class="nav-section">
                    { nav_btn(NavSection::Home, "Home", icon_home(15), None) }
                </div>

                <div class="nav-section">
                    <div class="nav-section-label">{ "Projects" }</div>
                    { nav_btn(NavSection::Workspaces, "Workspaces", icon_folder(15), None) }
                    { nav_btn(NavSection::Worksheets, "Worksheets", icon_worksheet(15), None) }
                    { nav_btn(NavSection::Dashboards, "Dashboards", icon_dashboard(15), None) }
                </div>

                <div class="nav-section">
                    <div class="nav-section-label">{ "Data" }</div>
                    { nav_btn(NavSection::Databases, "Databases", icon_database(15), Some(total_tables)) }
                    { nav_btn(NavSection::Upload, "Add Data", icon_upload(15), None) }
                </div>

                <div class="nav-section">
                    <div class="nav-section-label">{ "Monitoring" }</div>
                    { nav_btn(NavSection::History, "Query History", icon_history(15), None) }
                </div>
            </nav>

            <div class="sidebar-footer">
                <button
                    class="conn-chip"
                    title="Verificar conexión con FastAPI y actualizar catálogo"
                    onclick={props.on_refresh_all.reform(|_| ())}
                >
                    <span class={dot_cls} />
                    <div style="min-width: 0; line-height: 1.2;">
                        <div class="conn-label">{ db_name }</div>
                        <div class="conn-sub">
                            { if props.db_loading {
                                "Actualizando…"
                            } else if db_ok {
                                "FastAPI · SQLite"
                            } else {
                                "Sin conexión"
                            } }
                        </div>
                    </div>
                </button>
                <button
                    class="icon-btn"
                    title={if props.dark_mode { "Cambiar a modo claro" } else { "Cambiar a modo oscuro" }}
                    onclick={props.on_toggle_theme.reform(|_| ())}
                >
                    { if props.dark_mode { icon_sun(15) } else { icon_moon(15) } }
                </button>
            </div>
        </aside>
    }
}
