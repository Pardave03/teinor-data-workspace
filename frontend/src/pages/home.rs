use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::api;
use crate::components::icons::{
    icon_bars, icon_database, icon_flow, icon_play, icon_plus, icon_upload,
};
use crate::models::{
    DatabaseTreeResponse, HealthResponse, NavSection, QueryHistoryItem, SavedQueryRecord,
};

#[derive(Properties, PartialEq)]
pub struct HomePageProps {
    pub health: Option<HealthResponse>,
    pub db_tree: Option<DatabaseTreeResponse>,
    pub on_navigate: Callback<NavSection>,
    pub on_new_worksheet: Callback<()>,
    pub on_open_sql: Callback<(String, String)>,
    pub on_open_table: Callback<(String, String)>,
    pub on_refresh_all: Callback<()>,
}

#[function_component(HomePage)]
pub fn home_page(props: &HomePageProps) -> Html {
    let recent = use_state(Vec::<QueryHistoryItem>::new);
    let saved_count = use_state(|| 0usize);
    let loading = use_state(|| true);

    {
        let recent = recent.clone();
        let saved_count = saved_count.clone();
        let loading = loading.clone();
        let dep = props.db_tree.as_ref().map(DatabaseTreeResponse::total_tables);
        use_effect_with(dep, move |_| {
            spawn_local(async move {
                loading.set(true);
                if let Ok(hist) = api::get_query_history("", "", 6).await {
                    recent.set(hist.items);
                }
                if let Ok(sq) = api::get_saved_queries().await {
                    saved_count.set(sq.len());
                } else {
                    let _: Vec<SavedQueryRecord> = Vec::new();
                }
                loading.set(false);
            });
            || ()
        });
    }

    let bronze_n = props
        .db_tree
        .as_ref()
        .map(|t| t.tables_for("bronze").len())
        .unwrap_or(0);
    let silver_n = props
        .db_tree
        .as_ref()
        .map(|t| t.tables_for("silver").len())
        .unwrap_or(0);
    let gold_n = props
        .db_tree
        .as_ref()
        .map(|t| t.tables_for("gold").len())
        .unwrap_or(0);
    let total_tables = bronze_n + silver_n + gold_n;

    let db_path = props
        .health
        .as_ref()
        .map(|h| h.db_path.as_str())
        .unwrap_or("teinor.db");

    let steps: [(Html, &str, &str, String, NavSection); 4] = [
        (
            icon_upload(15),
            "1. Cargar",
            "Sube archivos CSV a Bronze",
            format!("{bronze_n} tablas bronze"),
            NavSection::Upload,
        ),
        (
            icon_flow(15),
            "2. Organizar",
            "Capas Bronze, Silver y Gold",
            format!("{total_tables} tablas totales"),
            NavSection::Pipelines,
        ),
        (
            icon_play(14),
            "3. Consultar",
            "SQL sobre SQLite",
            format!("{} guardadas", *saved_count),
            NavSection::Worksheets,
        ),
        (
            icon_bars(15),
            "4. Visualizar",
            "Dashboards e indicadores",
            format!("{gold_n} tablas gold"),
            NavSection::Dashboards,
        ),
    ];

    let layers: [(&str, usize); 3] = [("bronze", bronze_n), ("silver", silver_n), ("gold", gold_n)];

    html! {
        <div class="pad">
            <h2>{ "Bienvenido a TEINOR Data Workspace" }</h2>
            <p class="mut" style="margin: 0 0 14px;">{ "Sigue tus datos desde la carga hasta el dashboard." }</p>

            <div class="home-flow">
                { for steps.into_iter().enumerate().map(|(idx, (ic, title, desc, meta, nav))| {
                    let cb = props.on_navigate.reform(move |_| nav);
                    html! {
                        <>
                            <div class="card home-flow-card" onclick={cb}>
                                <div class="row" style="gap: 7px;">
                                    { ic }
                                    <b>{ title }</b>
                                </div>
                                <div class="mut" style="margin: 4px 0; font-size: 12.5px;">{ desc }</div>
                                <div style="color: var(--brand); font-weight: 500;">{ meta }</div>
                            </div>
                            { if idx < 3 {
                                html! { <span class="mut home-flow-arrow">{ "›" }</span> }
                            } else { html! {} } }
                        </>
                    }
                }) }
            </div>

            <div class="row-wrap" style="margin: 14px 0 22px; gap: 8px;">
                <button class="btn-pri" onclick={props.on_new_worksheet.reform(|_| ())}>
                    { icon_plus(14) }
                    <span>{ "Archivo SQL" }</span>
                </button>
                <button onclick={props.on_navigate.reform(|_| NavSection::Databases)}>
                    { icon_database(14) }
                    <span>{ "Ver tablas" }</span>
                </button>
                <button onclick={props.on_navigate.reform(|_| NavSection::Upload)}>
                    { icon_upload(14) }
                    <span>{ "Subir CSV" }</span>
                </button>
            </div>

            <div class="card">
                <div class="li" style="cursor: default;">
                    <b>{ "Consultas recientes" }</b>
                    <button
                        class="g"
                        style="padding: 2px 6px; font-size: 12px; color: var(--brand);"
                        onclick={props.on_navigate.reform(|_| NavSection::History)}
                    >
                        { "Ver historial" }
                    </button>
                </div>
                { if recent.is_empty() {
                    html! {
                        <div class="li" style="cursor: default;">
                            <span class="mut">
                                { if *loading { "Cargando consultas recientes…" } else { "Aún no hay consultas ejecutadas. Crea un archivo SQL para comenzar." } }
                            </span>
                        </div>
                    }
                } else {
                    html! {
                        <>
                            { for recent.iter().take(4).map(|item| {
                                let sql_c = item.query_text.clone();
                                let title_c = format!("Query #{}.sql", item.id);
                                let open_cb = props.on_open_sql.reform(move |_| (sql_c.clone(), title_c.clone()));
                                html! {
                                    <div class="li" onclick={open_cb}>
                                        <span class="row" style="min-width: 0; flex: 1;">
                                            <span class="sq">{ "SQL" }</span>
                                            <span class="truncate mono" style="font-size: 12px;">{ &item.query_text }</span>
                                        </span>
                                        <span class="mut" style="white-space: nowrap; font-size: 12px;">{ &item.executed_at }</span>
                                    </div>
                                }
                            }) }
                        </>
                    }
                } }
            </div>

            <div class="card" style="margin-top: 18px;">
                <div class="li" style="cursor: default;">
                    <b>{ "Capas de datos" }</b>
                    <span class="mut mono" style="font-size: 12px;">{ format!("sqlite://{db_path}") }</span>
                </div>
                { for layers.into_iter().map(|(layer, count)| {
                    let first_table = props
                        .db_tree
                        .as_ref()
                        .and_then(|t| t.tables_for(layer).first().cloned());
                    let on_click = {
                        let on_open_table = props.on_open_table.clone();
                        let on_navigate = props.on_navigate.clone();
                        let layer_s = layer.to_string();
                        Callback::from(move |_| {
                            if let Some(tbl) = &first_table {
                                on_open_table.emit((layer_s.clone(), tbl.clone()));
                            } else {
                                on_navigate.emit(NavSection::Databases);
                            }
                        })
                    };
                    html! {
                        <div class="li" onclick={on_click}>
                            <span>{ layer }</span>
                            <span class="mut">{ format!("{count} tablas") }</span>
                        </div>
                    }
                }) }
            </div>
        </div>
    }
}
