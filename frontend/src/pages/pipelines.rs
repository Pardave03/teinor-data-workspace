use yew::prelude::*;

use crate::components::icons::{icon_table, icon_upload};
use crate::models::DatabaseTreeResponse;

#[derive(Properties, PartialEq)]
pub struct PipelinesPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub on_open_table: Callback<(String, String)>,
    pub on_open_upload: Callback<()>,
}

#[function_component(PipelinesPage)]
pub fn pipelines_page(props: &PipelinesPageProps) -> Html {
    let layers: [(&str, &str); 3] = [
        ("bronze", "Ingesta cruda (CSV)"),
        ("silver", "Limpieza y validación"),
        ("gold", "Analítica y reportes"),
    ];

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

    html! {
        <div class="pad" style="max-width: none;">
            <div class="row-between" style="margin-bottom: 6px;">
                <h2>{ "Pipelines" }</h2>
                <button class="btn-pri" onclick={props.on_open_upload.reform(|_| ())}>
                    { icon_upload(14) }
                    <span>{ "Subir CSV a Bronze" }</span>
                </button>
            </div>
            <p class="mut" style="margin: 0 0 16px;">
                { "Visualiza las tablas actuales de cada capa Medallion. Haz click en cualquier tabla para inspeccionarla." }
            </p>

            <div class="pipe-layers">
                { for layers.into_iter().enumerate().map(|(i, (schema, desc))| {
                    let tables = props
                        .db_tree
                        .as_ref()
                        .map(|t| t.tables_for(schema).to_vec())
                        .unwrap_or_default();
                    html! {
                        <>
                            <div class="card" style="flex: 1; min-width: 220px;">
                                <div class="li" style="cursor: default;">
                                    <b>{ schema }</b>
                                    <span class="mut">{ format!("{} tablas", tables.len()) }</span>
                                </div>
                                { if tables.is_empty() {
                                    html! {
                                        <div class="li" style="cursor: default;">
                                            <span class="mut" style="font-size: 12px;">{ format!("Sin tablas · {desc}") }</span>
                                        </div>
                                    }
                                } else {
                                    html! {
                                        <>
                                            { for tables.into_iter().map(|tbl| {
                                                let s_c = schema.to_string();
                                                let t_c = tbl.clone();
                                                let cb = props.on_open_table.reform(move |_| (s_c.clone(), t_c.clone()));
                                                html! {
                                                    <div class="li" onclick={cb}>
                                                        <span class="row" style="gap: 7px;">
                                                            { icon_table(14) }
                                                            <span class="truncate">{ tbl }</span>
                                                        </span>
                                                    </div>
                                                }
                                            }) }
                                        </>
                                    }
                                } }
                            </div>
                            { if i < 2 {
                                html! { <span class="mut home-flow-arrow">{ "›" }</span> }
                            } else { html! {} } }
                        </>
                    }
                }) }
            </div>

            <div class="card" style="overflow-x: auto;">
                <table>
                    <thead>
                        <tr>
                            <th>{ "Etapa" }</th>
                            <th>{ "Origen" }</th>
                            <th>{ "Destino" }</th>
                            <th style="text-align: right;">{ "Tablas" }</th>
                            <th>{ "Estado" }</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr>
                            <td>{ "1. Raw Ingestion" }</td>
                            <td class="mut">{ "Archivo CSV" }</td>
                            <td>{ "bronze" }</td>
                            <td class="num">{ bronze_n }</td>
                            <td><span class="tag ok">{ "Activo" }</span></td>
                        </tr>
                        <tr>
                            <td>{ "2. Refinement" }</td>
                            <td>{ "bronze" }</td>
                            <td>{ "silver" }</td>
                            <td class="num">{ silver_n }</td>
                            <td><span class="tag">{ if silver_n > 0 { "Con tablas" } else { "Pendiente" } }</span></td>
                        </tr>
                        <tr>
                            <td>{ "3. Analytics Marts" }</td>
                            <td>{ "silver" }</td>
                            <td>{ "gold" }</td>
                            <td class="num">{ gold_n }</td>
                            <td><span class="tag">{ if gold_n > 0 { "Con tablas" } else { "Pendiente" } }</span></td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </div>
    }
}
