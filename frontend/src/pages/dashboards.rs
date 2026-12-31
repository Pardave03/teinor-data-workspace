use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlSelectElement;
use yew::prelude::*;

use crate::api;
use crate::charts::SvgChart;
use crate::models::{format_number_compact, DashboardSummaryResponse, DatabaseTreeResponse};

#[derive(Properties, PartialEq)]
pub struct DashboardsPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
}

#[function_component(DashboardsPage)]
pub fn dashboards_page(props: &DashboardsPageProps) -> Html {
    let selected_table = use_state(String::new);
    let summary = use_state(|| None::<DashboardSummaryResponse>);
    let loading = use_state(|| true);
    let error = use_state(|| None::<String>);

    {
        let selected = (*selected_table).clone();
        let summary = summary.clone();
        let loading = loading.clone();
        let error = error.clone();
        use_effect_with(selected.clone(), move |_| {
            spawn_local(async move {
                loading.set(true);
                error.set(None);
                let arg = if selected.is_empty() { None } else { Some(selected.as_str()) };
                match api::get_dashboard_summary(arg).await {
                    Ok(s) => summary.set(Some(s)),
                    Err(e) => error.set(Some(e)),
                }
                loading.set(false);
            });
            || ()
        });
    }

    let tables: Vec<String> = props
        .db_tree
        .as_ref()
        .map(|t| t.all_qualified().into_iter().map(|(_, tbl)| tbl).collect())
        .unwrap_or_default();

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "Dashboards" }</h1>
                        <span class="pill pill-ok">{ "KPIs conectados a FastAPI" }</span>
                    </div>
                    <p class="page-desc">{ "Indicadores y gráficos generados en Rust a partir de tu tabla activa en SQLite." }</p>
                </div>
                <div style="min-width: 210px;">
                    <select
                        class="select"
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
                        { for tables.iter().map(|t| html! { <option value={t.clone()}>{ t }</option> }) }
                    </select>
                </div>
            </div>

            { if let Some(err) = (*error).as_ref() {
                html! { <div class="alert-err">{ err }</div> }
            } else { html! {} } }

            { if *loading {
                html! { <div class="card"><div class="card-body">{ "Cargando métricas..." }</div></div> }
            } else if let Some(s) = (*summary).as_ref() {
                html! {
                    <>
                        <div class="grid-4">
                            <div class="kpi-card">
                                <span class="kpi-label">{ "Tablas totales" }</span>
                                <span class="kpi-value">{ s.total_tables }</span>
                                <span class="kpi-hint">{ s.analyzed_table.as_deref().map(|t| format!("Analizada: {t}")).unwrap_or_else(|| "Sin tabla".into()) }</span>
                            </div>
                            <div class="kpi-card">
                                <span class="kpi-label">{ "Registros totales" }</span>
                                <span class="kpi-value">{ s.total_records }</span>
                                <span class="kpi-hint">{ "En catálogo SQLite" }</span>
                            </div>
                            <div class="kpi-card">
                                <span class="kpi-label">{ "Unidades vendidas" }</span>
                                <span class="kpi-value">{ s.total_sales.map(format_number_compact).unwrap_or_else(|| "—".into()) }</span>
                                <span class="kpi-hint">{ "Suma de cantidad" }</span>
                            </div>
                            <div class="kpi-card">
                                <span class="kpi-label">{ "Ingresos totales" }</span>
                                <span class="kpi-value">{ s.total_revenue.map(|v| format!("S/ {}", format_number_compact(v))).unwrap_or_else(|| "—".into()) }</span>
                                <span class="kpi-hint">{ "Monto calculado en Rust" }</span>
                            </div>
                        </div>

                        <div class="grid-2">
                            <SvgChart title="Evolución por fecha" data={s.sales_by_date.clone()} line_mode={true} />
                            <SvgChart title="Ingresos por categoría" data={s.sales_by_category.clone()} />
                        </div>

                        <SvgChart title="Top productos por unidades" data={s.top_products.clone()} />
                    </>
                }
            } else { html! {} } }
        </div>
    }
}
