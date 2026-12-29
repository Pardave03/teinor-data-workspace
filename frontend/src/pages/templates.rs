use yew::prelude::*;

use crate::components::icons::icon_play;
use crate::models::DatabaseTreeResponse;

#[derive(Properties, PartialEq)]
pub struct TemplatesPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub on_open_sql: Callback<(String, String)>,
}

struct SqlTemplate {
    title: &'static str,
    category: &'static str,
    description: &'static str,
    filename: &'static str,
    sql: String,
}

#[function_component(TemplatesPage)]
pub fn templates_page(props: &TemplatesPageProps) -> Html {
    let first_table = props
        .db_tree
        .as_ref()
        .and_then(|t| t.all_qualified().into_iter().next())
        .map(|(_, tbl)| tbl);

    let sample_tbl = first_table.as_deref().unwrap_or("sqlite_master");

    let templates = vec![
        SqlTemplate {
            title: "Explorar catálogo",
            category: "Esquema",
            description: "Lista todas las tablas disponibles y su estructura SQL.",
            filename: "catalogo_tablas.sql",
            sql: "SELECT name AS tabla, sql\nFROM sqlite_master\nWHERE type = 'table'\nORDER BY name;".to_string(),
        },
        SqlTemplate {
            title: "Vista rápida de tabla",
            category: "Exploración",
            description: "Muestra las primeras 100 filas para inspeccionar columnas y datos.",
            filename: "vista_rapida.sql",
            sql: format!("SELECT *\nFROM \"{sample_tbl}\"\nLIMIT 100;"),
        },
        SqlTemplate {
            title: "Conteo total de registros",
            category: "Calidad",
            description: "Cuenta rápidamente cuántas filas contiene una tabla.",
            filename: "conteo_registros.sql",
            sql: format!("SELECT COUNT(*) AS total_registros\nFROM \"{sample_tbl}\";"),
        },
        SqlTemplate {
            title: "Últimas 50 filas",
            category: "Auditoría",
            description: "Consulta los registros insertados más recientemente.",
            filename: "ultimas_filas.sql",
            sql: format!("SELECT *\nFROM \"{sample_tbl}\"\nORDER BY rowid DESC\nLIMIT 50;"),
        },
        SqlTemplate {
            title: "Muestra con CTE (WITH)",
            category: "Análisis",
            description: "Base lista para transformar datos usando consultas encadenadas.",
            filename: "muestra_cte.sql",
            sql: format!(
                "WITH base AS (\n    SELECT *\n    FROM \"{sample_tbl}\"\n    LIMIT 500\n)\nSELECT COUNT(*) AS muestra\nFROM base;"
            ),
        },
        SqlTemplate {
            title: "Tablas y vistas",
            category: "Esquema",
            description: "Lista todos los objetos consultables del servidor por tipo.",
            filename: "objetos_bd.sql",
            sql: "SELECT type AS tipo, name AS objeto\nFROM sqlite_master\nWHERE type IN ('table', 'view')\nORDER BY type, name;".to_string(),
        },
    ];

    html! {
        <div class="pad" style="max-width: none;">
            <h2>{ "Templates" }</h2>
            <p class="mut" style="margin: 0 0 16px;">
                { match first_table.as_deref() {
                    Some(tbl) => format!("Plantillas SQL listas para usar (usando la tabla real «{tbl}»). Haz click para abrir en el editor."),
                    None => "Plantillas SQL listas para usar. Haz click en cualquiera para abrirla en el editor.".to_string(),
                } }
            </p>

            <div class="tpl-grid">
                { for templates.into_iter().map(|tpl| {
                    let sql_c = tpl.sql.clone();
                    let name_c = tpl.filename.to_string();
                    let open_cb = props.on_open_sql.reform(move |_| (sql_c.clone(), name_c.clone()));
                    html! {
                        <div class="card tpl-card">
                            <div class="row-between">
                                <span class="row" style="gap: 7px;">
                                    <span class="sq">{ "SQL" }</span>
                                    <b style="font-size: 13.5px;">{ tpl.title }</b>
                                </span>
                                <span class="tag">{ tpl.category }</span>
                            </div>
                            <p class="mut" style="margin: 0; font-size: 12.5px;">{ tpl.description }</p>
                            <pre class="tpl-code mono">{ &tpl.sql }</pre>
                            <div class="row-between" style="margin-top: auto;">
                                <span class="mut mono" style="font-size: 11px;">{ tpl.filename }</span>
                                <button class="btn-pri" style="font-size: 12px; padding: 4px 10px;" onclick={open_cb}>
                                    { icon_play(11) }
                                    <span>{ "Usar plantilla" }</span>
                                </button>
                            </div>
                        </div>
                    }
                }) }
            </div>
        </div>
    }
}
