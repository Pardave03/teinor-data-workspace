use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlSelectElement;
use yew::prelude::*;

use crate::api;
use crate::charts::{ChartKind, SvgChart};
use crate::components::icons::{
    icon_alert, icon_dashboard, icon_layers, icon_play, icon_refresh, icon_table, icon_upload,
};
use crate::models::{
    format_decimal_commas, format_int_commas, CatalogEntry, DashboardSummaryResponse,
    DatabaseTreeResponse,
};

#[derive(Properties, PartialEq)]
pub struct DashboardsPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub initial_table: Option<String>,
    pub on_open_sql: Callback<(String, String)>,
    pub on_navigate_upload: Callback<()>,
}

#[function_component(DashboardsPage)]
pub fn dashboards_page(props: &DashboardsPageProps) -> Html {
    let selected_table = use_state(|| props.initial_table.clone().unwrap_or_default());
    let summary = use_state(|| None::<DashboardSummaryResponse>);
    let catalog = use_state(Vec::<CatalogEntry>::new);
    let loading = use_state(|| true);
    let error = use_state(|| None::<String>);
    let reload_tick = use_state(|| 0u32);

    {
        let selected_table = selected_table.clone();
        let initial = props.initial_table.clone();
        use_effect_with(initial, move |init| {
            if let Some(tbl) = init {
                selected_table.set(tbl.clone());
            }
            || ()
        });
    }

    {
        let selected = (*selected_table).clone();
        let tick = *reload_tick;
        let summary = summary.clone();
        let catalog = catalog.clone();
        let loading = loading.clone();
        let error = error.clone();
        use_effect_with((selected.clone(), tick), move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                let arg = if selected.trim().is_empty() {
                    None
                } else {
                    Some(selected.as_str())
                };
                match api::get_dashboard_summary(arg).await {
                    Ok(s) => summary.set(Some(s)),
                    Err(e) => error.set(Some(e)),
                }
                if let Ok(entries) = api::get_catalog().await {
                    catalog.set(entries);
                }
                loading.set(false);
            });
            || ()
        });
    }

    let tables: Vec<(String, String)> = props
        .db_tree
        .as_ref()
        .map(DatabaseTreeResponse::all_qualified)
        .unwrap_or_default();

    let analyzed_opt = summary
        .as_ref()
        .and_then(|s| s.analyzed_table.clone());

    let layer_stats: Vec<(&'static str, &'static str, usize, i64)> = [
        ("bronze", "Bronze"),
        ("silver", "Silver"),
        ("gold", "Gold"),
    ]
    .iter()
    .map(|(key, label)| {
        if !catalog.is_empty() {
            let matching: Vec<&CatalogEntry> = catalog
                .iter()
                .filter(|c| c.schema_name.eq_ignore_ascii_case(key))
                .collect();
            let tbl_count = matching.len();
            let row_sum: i64 = matching.iter().map(|c| c.row_count).sum();
            (*key, *label, tbl_count, row_sum)
        } else {
            let tbl_count = props
                .db_tree
                .as_ref()
                .map(|t| t.tables_for(key).len())
                .unwrap_or(0);
            (*key, *label, tbl_count, 0)
        }
    })
    .collect();

    let total_layer_rows: i64 = layer_stats.iter().map(|(_, _, _, r)| *r).sum();
    let total_layer_tables: usize = layer_stats.iter().map(|(_, _, t, _)| *t).sum();

    html! {
        <div class="page-scroll">
            <div class="page-container">
                <div class="page-header">
                    <div>
                        <div class="row-wrap" style="gap: 8px;">
                            <h1 class="page-title">{ "Dashboards" }</h1>
                            { if let Some(tbl) = &analyzed_opt {
                                html! {
                                    <span class="badge badge-brand mono">
                                        { icon_table(11) }
                                        <span>{ tbl }</span>
                                    </span>
                                }
                            } else { html! {} } }
                        </div>
                        <p class="page-desc">
                            { "Indicadores clave, distribución por capas Medallion y series agregadas directamente desde SQLite." }
                        </p>
                    </div>

                    <div class="row-wrap" style="gap: 6px;">
                        <select
                            class="select mono"
                            style="min-width: 210px;"
                            value={(*selected_table).clone()}
                            onchange={{
                                let selected_table = selected_table.clone();
                                Callback::from(move |e: Event| {
                                    if let Some(el) = e.target_dyn_into::<HtmlSelectElement>() {
                                        selected_table.set(el.value());
                                    }
                                })
                            }}
                        >
                            <option value="">{ "Última tabla registrada" }</option>
                            { for tables.iter().map(|(sc, tbl)| {
                                html! { <option value={tbl.clone()}>{ format!("{sc}.{tbl}") }</option> }
                            }) }
                        </select>

                        <button
                            class="btn"
                            disabled={*loading}
                            onclick={{
                                let reload_tick = reload_tick.clone();
                                Callback::from(move |_| reload_tick.set(*reload_tick + 1))
                            }}
                        >
                            { icon_refresh(12) }
                            <span>{ "Actualizar" }</span>
                        </button>

                        { if let Some(tbl) = analyzed_opt.clone() {
                            html! {
                                <button
                                    class="btn btn-primary"
                                    onclick={props.on_open_sql.reform(move |_| {
                                        (format!("SELECT *\nFROM \"{tbl}\"\nLIMIT 100;"), format!("{tbl}.sql"))
                                    })}
                                >
                                    { icon_play(10) }
                                    <span>{ "Ver SQL" }</span>
                                </button>
                            }
                        } else { html! {} } }
                    </div>
                </div>

                { if let Some(err) = (*error).as_ref() {
                    html! {
                        <div class="alert alert-err">
                            { icon_alert(15) }
                            <span>{ err }</span>
                        </div>
                    }
                } else { html! {} } }

                { if *loading {
                    html! {
                        <div class="card">
                            <div class="empty-state">
                                { icon_dashboard(22) }
                                <div class="empty-state-title">{ "Calculando métricas desde SQLite…" }</div>
                            </div>
                        </div>
                    }
                } else if let Some(s) = (*summary).as_ref() {
                    if s.total_tables == 0 {
                        html! {
                            <div class="card">
                                <div class="empty-state" style="padding: 48px 20px;">
                                    { icon_dashboard(26) }
                                    <div class="empty-state-title">{ "Aún no hay datos para analizar" }</div>
                                    <div class="empty-state-desc">
                                        { "Carga un archivo CSV (por ejemplo con columnas fecha, categoria, producto, cantidad y precio_unitario) para generar indicadores y gráficos automáticamente." }
                                    </div>
                                    <button class="btn btn-primary" onclick={props.on_navigate_upload.reform(|_| ())}>
                                        { icon_upload(13) }
                                        <span>{ "Cargar primer CSV" }</span>
                                    </button>
                                </div>
                            </div>
                        }
                    } else {
                        let no_charts = s.sales_by_date.is_empty()
                            && s.sales_by_category.is_empty()
                            && s.top_products.is_empty();

                        html! {
                            <>
                                <div class="kpi-grid">
                                    <div class="kpi-card">
                                        <span class="kpi-label">{ "Tablas en catálogo" }</span>
                                        <span class="kpi-value">{ format_int_commas(s.total_tables as i64) }</span>
                                        <span class="kpi-sub">
                                            { s.analyzed_table.as_deref().map(|t| format!("Analizando: {t}")).unwrap_or_else(|| "Sin tabla seleccionada".into()) }
                                        </span>
                                    </div>
                                    <div class="kpi-card">
                                        <span class="kpi-label">{ "Registros totales" }</span>
                                        <span class="kpi-value">{ format_int_commas(s.total_records) }</span>
                                        <span class="kpi-sub">{ "Suma del catálogo SQLite" }</span>
                                    </div>
                                    <div class="kpi-card">
                                        <span class="kpi-label">{ "Unidades vendidas" }</span>
                                        <span class="kpi-value">
                                            { s.total_sales.map(|v| format_int_commas(v.round() as i64)).unwrap_or_else(|| "—".into()) }
                                        </span>
                                        <span class="kpi-sub">
                                            { if s.total_sales.is_some() { "Suma de cantidad / unidades" } else { "Requiere columna cantidad o qty" } }
                                        </span>
                                    </div>
                                    <div class="kpi-card">
                                        <span class="kpi-label">{ "Ingresos totales" }</span>
                                        <span class="kpi-value">
                                            { s.total_revenue.map(|v| format!("S/ {}", format_decimal_commas(v))).unwrap_or_else(|| "—".into()) }
                                        </span>
                                        <span class="kpi-sub">
                                            { if s.total_revenue.is_some() { "Calculado en el backend" } else { "Requiere monto o cantidad × precio" } }
                                        </span>
                                    </div>
                                </div>

                                <div class="card">
                                    <div class="card-header">
                                        <span class="card-title">
                                            { icon_layers(14) }
                                            <span>{ "Distribución de datos por capas" }</span>
                                        </span>
                                        <span class="badge tabular">
                                            { format!("{} datasets · {} filas", total_layer_tables, format_int_commas(total_layer_rows)) }
                                        </span>
                                    </div>
                                    <div class="card-body">
                                        <div class="medallion-cards-3">
                                            { for layer_stats.iter().map(|(key, label, tbl_n, row_n)| {
                                                let pct = if total_layer_rows > 0 {
                                                    ((*row_n as f64) / (total_layer_rows as f64) * 100.0).clamp(0.0, 100.0)
                                                } else if total_layer_tables > 0 {
                                                    ((*tbl_n as f64) / (total_layer_tables as f64) * 100.0).clamp(0.0, 100.0)
                                                } else {
                                                    0.0
                                                };
                                                let bar_color = format!("var(--{key})");
                                                html! {
                                                    <div class="medallion-item">
                                                        <div class="row-between">
                                                            <div class="row" style="gap: 7px;">
                                                                <span class={format!("layer-dot {key}")} />
                                                                <strong style="font-size: 12.5px;">{ *label }</strong>
                                                            </div>
                                                            <span class={format!("badge badge-{key} tabular")}>
                                                                { format!("{tbl_n} tabla{}", if *tbl_n == 1 { "" } else { "s" }) }
                                                            </span>
                                                        </div>
                                                        <div class="row-between" style="font-size: 11.5px;">
                                                            <span class="mono tabular" style="font-weight: 600; color: var(--text);">
                                                                { format!("{} filas", format_int_commas(*row_n)) }
                                                            </span>
                                                            <span class="muted tabular">{ format!("{pct:.0}%") }</span>
                                                        </div>
                                                        <div style="height: 6px; border-radius: 999px; background: var(--bg-surface); border: 1px solid var(--border-subtle); overflow: hidden;">
                                                            <div style={format!("width: {pct:.1}%; height: 100%; background: {bar_color}; border-radius: 999px; transition: width 0.2s ease;")} />
                                                        </div>
                                                    </div>
                                                }
                                            }) }
                                        </div>
                                    </div>
                                </div>

                                { if no_charts {
                                    html! {
                                        <div class="alert alert-info">
                                            { icon_alert(15) }
                                            <span>
                                                { "La tabla seleccionada no incluye columnas reconocidas para gráficos automáticos (fecha/date, categoria/category, producto/product, cantidad/qty, monto/precio_unitario). Puedes consultarla y graficar cualquier columna desde Worksheets." }
                                            </span>
                                        </div>
                                    }
                                } else { html! {} } }

                                <div class="charts-grid-2">
                                    <SvgChart
                                        title="Evolución por fecha"
                                        data={s.sales_by_date.clone()}
                                        kind={ChartKind::Line}
                                        value_prefix={if s.total_revenue.is_some() { Some("S/ ".to_string()) } else { None }}
                                        empty_hint={Some("Requiere una columna fecha / date y una métrica numérica.".to_string())}
                                    />
                                    <SvgChart
                                        title="Distribución por categoría"
                                        data={s.sales_by_category.clone()}
                                        kind={ChartKind::Bar}
                                        value_prefix={if s.total_revenue.is_some() { Some("S/ ".to_string()) } else { None }}
                                        empty_hint={Some("Requiere una columna categoria / canal / segmento.".to_string())}
                                    />
                                </div>

                                <div class="home-grid">
                                    <SvgChart
                                        title="Top productos"
                                        data={s.top_products.clone()}
                                        kind={ChartKind::HorizontalBar}
                                        empty_hint={Some("Requiere una columna producto / product / item.".to_string())}
                                    />

                                    <div class="card">
                                        <div class="card-header">
                                            <span class="card-title">{ "Ranking Top Productos" }</span>
                                            <span class="badge tabular">{ s.top_products.len() }</span>
                                        </div>
                                        { if s.top_products.is_empty() {
                                            html! {
                                                <div class="card-body muted" style="font-size: 12px;">
                                                    { "Sin datos de ranking disponibles para esta tabla." }
                                                </div>
                                            }
                                        } else {
                                            html! {
                                                <table class="simple-table">
                                                    <thead>
                                                        <tr>
                                                            <th style="width: 36px;">{ "#" }</th>
                                                            <th>{ "Producto" }</th>
                                                            <th style="text-align: right;">{ "Valor" }</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        { for s.top_products.iter().enumerate().map(|(i, item)| {
                                                            html! {
                                                                <tr>
                                                                    <td class="mono muted tabular">{ i + 1 }</td>
                                                                    <td class="truncate" style="max-width: 190px;" title={item.label.clone()}>{ &item.label }</td>
                                                                    <td class="mono tabular" style="text-align: right; font-weight: 600;">
                                                                        { format_decimal_commas(item.value) }
                                                                    </td>
                                                                </tr>
                                                            }
                                                        }) }
                                                    </tbody>
                                                </table>
                                            }
                                        } }
                                    </div>
                                </div>
                            </>
                        }
                    }
                } else { html! {} } }
            </div>
        </div>
    }
}
