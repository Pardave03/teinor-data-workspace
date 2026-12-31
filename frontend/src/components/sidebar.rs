use yew::prelude::*;

use crate::models::{DatabaseTreeResponse, NavSection};

#[derive(Properties, PartialEq)]
pub struct SidebarProps {
    pub active_nav: NavSection,
    pub active_role: String,
    pub user_name: String,
    pub collapsed: bool,
    pub dark_mode: bool,
    pub db_tree: Option<DatabaseTreeResponse>,
    pub db_loading: bool,
    pub on_change_role: Callback<String>,
    pub on_toggle_collapse: Callback<()>,
    pub on_toggle_theme: Callback<()>,
    pub on_refresh_db: Callback<()>,
    pub on_navigate: Callback<NavSection>,
    pub on_new_sql: Callback<()>,
    pub on_open_table: Callback<(String, String)>,
    pub on_logout: Callback<()>,
}

#[function_component(Sidebar)]
pub fn sidebar(props: &SidebarProps) -> Html {
    let create_open = use_state(|| false);
    let transform_open = use_state(|| false);
    let ai_open = use_state(|| false);
    let horizon_open = use_state(|| false);
    let tables_open = use_state(|| false);
    let user_menu_open = use_state(|| false);

    let bronze_n = props.db_tree.as_ref().map(|t| t.tables_for("bronze").len()).unwrap_or(0);
    let silver_n = props.db_tree.as_ref().map(|t| t.tables_for("silver").len()).unwrap_or(0);
    let gold_n = props.db_tree.as_ref().map(|t| t.tables_for("gold").len()).unwrap_or(0);
    let total_tables = bronze_n + silver_n + gold_n;

    // Iniciales dinámicas: primera letra del primer nombre y del último apellido.
    let user_initials = {
        let parts: Vec<&str> = props.user_name.split_whitespace().collect();
        let first = parts.first().and_then(|part| part.chars().next());
        let last = parts.last().and_then(|part| part.chars().next());
        match (first, last) {
            (Some(a), Some(b)) if parts.len() > 1 => format!("{}{}", a.to_uppercase(), b.to_uppercase()),
            (Some(a), _) => a.to_uppercase().to_string(),
            _ => "U".to_string(),
        }
    };

    let transform_has_active = matches!(
        props.active_nav,
        NavSection::Pipelines
            | NavSection::Bronze
            | NavSection::Silver
            | NavSection::Gold
            | NavSection::SavedQueries
    );
    let ai_has_active = matches!(
        props.active_nav,
        NavSection::AgentStudio | NavSection::SemanticViews | NavSection::McpTools | NavSection::MlModels
    );
    let horizon_has_active = matches!(
        props.active_nav,
        NavSection::Catalog | NavSection::Governance | NavSection::Automations | NavSection::Settings
    );

    if props.collapsed {
        let items: [(NavSection, &str, &str); 10] = [
            (NavSection::Home, "Home", "⌂"),
            (NavSection::Search, "Search", "⌕"),
            (NavSection::Worksheets, "Worksheets SQL", "{ }"),
            (NavSection::Upload, "Ingestion (CSV)", "↑"),
            (NavSection::Pipelines, "Transformation & Lineage", "⇄"),
            (NavSection::Databases, "Databases", "▤"),
            (NavSection::Dashboards, "Dashboards", "▥"),
            (NavSection::Diagram, "Diagrama de Flujo", "❖"),
            (NavSection::AgentStudio, "AI · Agent Studio", "✦"),
            (NavSection::MlModels, "ML · Models", "◈"),
        ];

        return html! {
            <aside class="sidebar collapsed">
                <div class="sidebar-header" style="width: 100%; justify-content: center; padding: 0;">
                    <button class="brand-mark" style="border:0; cursor:pointer;" title="TEINOR" onclick={props.on_navigate.reform(|_| NavSection::Home)}>{ "T" }</button>
                </div>
                <div style="padding: 8px 0; display: flex; flex-direction: column; align-items: center; gap: 4px; flex: 1; overflow-y: auto; width: 100%;">
                    <button class="rail-btn" title="Expandir menú" onclick={props.on_toggle_collapse.reform(|_| ())}>{ "»" }</button>
                    { for items.iter().map(|(sec, title, glyph)| {
                        let s = *sec;
                        let cls = if props.active_nav == s { "rail-btn active" } else { "rail-btn" };
                        let cb = props.on_navigate.reform(move |_| s);
                        html! { <button class={cls} title={*title} onclick={cb}>{ *glyph }</button> }
                    }) }
                </div>
                <div style="padding: 8px 0; border-top: 1px solid var(--border); display: flex; flex-direction: column; align-items: center; gap: 4px; width: 100%;">
                    <button class="rail-btn" title="Cambiar tema" onclick={props.on_toggle_theme.reform(|_| ())}>
                        { if props.dark_mode { "☀" } else { "☾" } }
                    </button>
                    <button class={if props.active_nav == NavSection::Governance { "rail-btn active" } else { "rail-btn" }} title="Governance & RBAC" onclick={props.on_navigate.reform(|_| NavSection::Governance)}>{ "🛡" }</button>
                </div>
            </aside>
        };
    }

    let render_item = |sec: NavSection, glyph: &'static str, label: &'static str, badge: Option<String>| {
        let cls = if props.active_nav == sec { "nav-item active" } else { "nav-item" };
        let cb = props.on_navigate.reform(move |_| sec);
        html! {
            <button class={cls} onclick={cb}>
                <span style="width: 16px; text-align: center; font-size: 13px;">{ glyph }</span>
                <span class="nav-item-label">{ label }</span>
                { if let Some(b) = badge { html! { <span class="nav-badge">{ b }</span> } } else { html! {} } }
            </button>
        }
    };

    let quick_tables = props
        .db_tree
        .as_ref()
        .map(DatabaseTreeResponse::all_qualified)
        .unwrap_or_default();

    html! {
        <aside class="sidebar">
            <div class="sidebar-header">
                <button class="brand-btn" onclick={props.on_navigate.reform(|_| NavSection::Home)}>
                    <span class="brand-mark">{ "T" }</span>
                    <span class="brand-name">{ "TEINOR" }</span>
                </button>
                <div class="row-gap" style="gap: 2px;">
                    <button class="icon-btn" title="Actualizar catálogo" onclick={props.on_refresh_db.reform(|_| ())}>
                        { if props.db_loading { "…" } else { "↻" } }
                    </button>
                    <button class="icon-btn" title="Colapsar menú" onclick={props.on_toggle_collapse.reform(|_| ())}>{ "«" }</button>
                </div>
            </div>

            <div class="sidebar-actions">
                <button
                    class="btn btn-primary"
                    style="width: 100%;"
                    onclick={{
                        let create_open = create_open.clone();
                        Callback::from(move |_| create_open.set(!*create_open))
                    }}
                >
                    { "+ Create" }
                </button>

                { if *create_open {
                    html! {
                        <div class="dropdown-menu">
                            <button class="nav-item" onclick={{
                                let create_open = create_open.clone();
                                let on_new_sql = props.on_new_sql.clone();
                                Callback::from(move |_| { create_open.set(false); on_new_sql.emit(()); })
                            }}>{ "{ } SQL Worksheet" }</button>
                            <button class="nav-item" onclick={{
                                let create_open = create_open.clone();
                                let on_nav = props.on_navigate.clone();
                                Callback::from(move |_| { create_open.set(false); on_nav.emit(NavSection::Upload); })
                            }}>{ "↑ Add data (CSV)" }</button>
                            <button class="nav-item" onclick={{
                                let create_open = create_open.clone();
                                let on_nav = props.on_navigate.clone();
                                Callback::from(move |_| { create_open.set(false); on_nav.emit(NavSection::Pipelines); })
                            }}>{ "⇄ Dynamic Table / Pipeline" }</button>
                            <button class="nav-item" onclick={{
                                let create_open = create_open.clone();
                                let on_nav = props.on_navigate.clone();
                                Callback::from(move |_| { create_open.set(false); on_nav.emit(NavSection::SemanticViews); })
                            }}>{ "◇ Semantic View" }</button>
                            <button class="nav-item" onclick={{
                                let create_open = create_open.clone();
                                let on_nav = props.on_navigate.clone();
                                Callback::from(move |_| { create_open.set(false); on_nav.emit(NavSection::AgentStudio); })
                            }}>{ "✦ Cortex Agent" }</button>
                            <button class="nav-item" onclick={{
                                let create_open = create_open.clone();
                                let on_nav = props.on_navigate.clone();
                                Callback::from(move |_| { create_open.set(false); on_nav.emit(NavSection::MlModels); })
                            }}>{ "◈ ML Model" }</button>
                        </div>
                    }
                } else { html! {} } }

                <button
                    class={if props.active_nav == NavSection::Search { "btn btn-soft" } else { "btn" }}
                    style="width: 100%; justify-content: flex-start; color: var(--text-muted);"
                    onclick={props.on_navigate.reform(|_| NavSection::Search)}
                >
                    <span>{ "⌕" }</span>
                    <span>{ "Universal Search..." }</span>
                </button>
            </div>

            <nav class="sidebar-nav">
                <div>
                    <div class="nav-group-btn" style="cursor: default;">{ "WORKSPACE" }</div>
                    { render_item(NavSection::Home, "⌂", "Home", None) }
                    { render_item(NavSection::Worksheets, "{}", "Worksheets", None) }
                    { render_item(NavSection::Upload, "↑", "Ingestion (CSV)", None) }
                    { render_item(NavSection::Databases, "▤", "Databases", Some(total_tables.to_string())) }
                    { render_item(NavSection::Dashboards, "▥", "Dashboards", None) }
                    { render_item(NavSection::Diagram, "❖", "Diagrama de Flujo", None) }
                    { render_item(NavSection::History, "◷", "Query History", None) }
                    { render_item(NavSection::Activity, "▤", "Activity", None) }
                </div>

                <div>
                    <button
                        class="nav-group-btn"
                        onclick={{
                            let transform_open = transform_open.clone();
                            Callback::from(move |_| transform_open.set(!*transform_open))
                        }}
                    >
                        <span>{ if *transform_open || transform_has_active { "▾" } else { "▸" } }</span>
                        <span>{ "TRANSFORMATION" }</span>
                    </button>
                    { if *transform_open || transform_has_active {
                        html! {
                            <>
                                { render_item(NavSection::Pipelines, "⇄", "Pipelines & Lineage", None) }
                                { render_item(NavSection::SavedQueries, "★", "Saved Queries", None) }
                                { render_item(NavSection::Bronze, "●", "Bronze", Some(bronze_n.to_string())) }
                                { render_item(NavSection::Silver, "●", "Silver", Some(silver_n.to_string())) }
                                { render_item(NavSection::Gold, "●", "Gold", Some(gold_n.to_string())) }
                            </>
                        }
                    } else { html! {} } }
                </div>

                <div>
                    <button
                        class="nav-group-btn"
                        onclick={{
                            let ai_open = ai_open.clone();
                            Callback::from(move |_| ai_open.set(!*ai_open))
                        }}
                    >
                        <span>{ if *ai_open || ai_has_active { "▾" } else { "▸" } }</span>
                        <span>{ "AI · CORTEX & ML" }</span>
                    </button>
                    { if *ai_open || ai_has_active {
                        html! {
                            <>
                                { render_item(NavSection::AgentStudio, "✦", "Agent Studio", None) }
                                { render_item(NavSection::SemanticViews, "◇", "Semantic Views", None) }
                                { render_item(NavSection::McpTools, "⚒", "MCP & tools", None) }
                                { render_item(NavSection::MlModels, "◈", "ML Models", None) }
                            </>
                        }
                    } else { html! {} } }
                </div>

                <div>
                    <button
                        class="nav-group-btn"
                        onclick={{
                            let horizon_open = horizon_open.clone();
                            Callback::from(move |_| horizon_open.set(!*horizon_open))
                        }}
                    >
                        <span>{ if *horizon_open || horizon_has_active { "▾" } else { "▸" } }</span>
                        <span>{ "HORIZON & OPS" }</span>
                    </button>
                    { if *horizon_open || horizon_has_active {
                        html! {
                            <>
                                { render_item(NavSection::Catalog, "☰", "Data Catalog", None) }
                                { render_item(NavSection::Governance, "🛡", "Governance & RBAC", None) }
                                { render_item(NavSection::Automations, "⚡", "Automations", None) }
                                { render_item(NavSection::Settings, "⚙", "Settings", None) }
                            </>
                        }
                    } else { html! {} } }
                </div>

                <div style="border-top: 1px solid var(--border); padding-top: 8px;">
                    <button
                        class="nav-group-btn"
                        onclick={{
                            let tables_open = tables_open.clone();
                            Callback::from(move |_| tables_open.set(!*tables_open))
                        }}
                    >
                        <span>{ if *tables_open { "▾" } else { "▸" } }</span>
                        <span>{ format!("TABLAS ({total_tables})") }</span>
                    </button>
                    { if *tables_open {
                        if quick_tables.is_empty() {
                            html! { <div style="padding: 4px 10px; font-size: 11px; color: var(--text-muted);">{ "Sin tablas aún." }</div> }
                        } else {
                            html! {
                                <>
                                    { for quick_tables.into_iter().map(|(schema, tbl)| {
                                        let cb = {
                                            let on_open = props.on_open_table.clone();
                                            let s = schema.clone();
                                            let t = tbl.clone();
                                            Callback::from(move |_| on_open.emit((s.clone(), t.clone())))
                                        };
                                        html! {
                                            <button class="nav-item" style="font-size: 11.5px; padding: 5px 10px;" onclick={cb}>
                                                <span class="nav-item-label">{ tbl }</span>
                                                <span class="nav-badge">{ schema }</span>
                                            </button>
                                        }
                                    }) }
                                </>
                            }
                        }
                    } else { html! {} } }
                </div>
            </nav>

            <div class="sidebar-footer" style="flex-direction: column; align-items: stretch; gap: 7px;">
                <div class="row-between">
                    <div style="position: relative; min-width: 0; flex: 1;">
                        <button
                            class="user-chip user-chip-button"
                            type="button"
                            title="Abrir menú de usuario"
                            aria-expanded={user_menu_open.to_string()}
                            onclick={{
                                let user_menu_open = user_menu_open.clone();
                                Callback::from(move |_| user_menu_open.set(!*user_menu_open))
                            }}
                        >
                            <span class="avatar">{ user_initials }</span>
                            <div style="min-width: 0; line-height: 1.2; text-align: left;">
                                <div style="font-size: 11.5px; font-weight: 600;">{ &props.user_name }</div>
                                <div style="font-size: 10px; color: var(--text-muted);">{ &props.active_role }</div>
                            </div>
                            <span class="user-menu-chevron">{ if *user_menu_open { "⌃" } else { "⌄" } }</span>
                        </button>

                        { if *user_menu_open {
                            let user_menu_open = user_menu_open.clone();
                            let on_logout = props.on_logout.clone();
                            html! {
                                <div class="user-account-menu">
                                    <div class="user-account-info">
                                        <div class="user-account-name">{ &props.user_name }</div>
                                        <div class="user-account-role">{ &props.active_role }</div>
                                    </div>
                                    <button
                                        class="user-logout-button"
                                        type="button"
                                        onclick={Callback::from(move |_| {
                                            user_menu_open.set(false);
                                            on_logout.emit(());
                                        })}
                                    >
                                        <span>{"↪"}</span>
                                        <span>{"Cerrar sesión"}</span>
                                    </button>
                                </div>
                            }
                        } else { html! {} }}
                    </div>

                    <div class="row-gap" style="gap: 2px;">
                        <button class="icon-btn" title="Cambiar modo claro/oscuro" onclick={props.on_toggle_theme.reform(|_| ())}>
                            { if props.dark_mode { "☀" } else { "☾" } }
                        </button>
                        <button class="icon-btn" title="Settings" onclick={props.on_navigate.reform(|_| NavSection::Settings)}>
                            { "⚙" }
                        </button>
                    </div>
                </div>
            </div>
        </aside>
    }
}
