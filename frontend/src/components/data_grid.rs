use serde_json::Value;
use std::cmp::Ordering;
use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::components::icons::{icon_copy, icon_download, icon_search, icon_table};
use crate::models::{
    copy_text_to_clipboard, format_int_commas, is_json_null, json_as_f64, json_cell_to_string,
    trigger_csv_download,
};

#[derive(Properties, PartialEq)]
pub struct DataGridProps {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    #[prop_or_else(|| "resultados.csv".to_string())]
    pub export_filename: String,
    #[prop_or_else(|| "Sin filas para mostrar.".to_string())]
    pub empty_message: String,
    #[prop_or_default]
    pub on_notify: Option<Callback<String>>,
}

#[function_component(DataGrid)]
pub fn data_grid(props: &DataGridProps) -> Html {
    let filter_text = use_state(String::new);
    let sort_state = use_state(|| None::<(usize, bool)>); // (col_idx, ascending)
    let active_cell = use_state(|| None::<(usize, usize, String, String)>); // (row_i, col_i, col_name, full_val)

    let numeric_cols: Vec<bool> = props
        .columns
        .iter()
        .enumerate()
        .map(|(col_idx, _)| {
            let mut saw_value = false;
            let mut all_numeric = true;
            for row in props.rows.iter().take(100) {
                if let Some(cell) = row.get(col_idx) {
                    if is_json_null(cell) {
                        continue;
                    }
                    saw_value = true;
                    if !cell.is_number() {
                        all_numeric = false;
                        break;
                    }
                }
            }
            saw_value && all_numeric
        })
        .collect();

    let needle = filter_text.trim().to_lowercase();
    let mut visible_rows: Vec<(usize, &Vec<Value>)> = props
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            if needle.is_empty() {
                return true;
            }
            row.iter()
                .any(|cell| json_cell_to_string(cell).to_lowercase().contains(&needle))
        })
        .collect();

    if let Some((col_idx, asc)) = *sort_state {
        visible_rows.sort_by(|(_, a), (_, b)| {
            let va = a.get(col_idx);
            let vb = b.get(col_idx);
            let a_null = va.map(is_json_null).unwrap_or(true);
            let b_null = vb.map(is_json_null).unwrap_or(true);
            match (a_null, b_null) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater, // nulls last
                (false, true) => Ordering::Less,
                (false, false) => {
                    let va = va.unwrap();
                    let vb = vb.unwrap();
                    let ord = match (json_as_f64(va), json_as_f64(vb)) {
                        (Some(na), Some(nb)) => na.partial_cmp(&nb).unwrap_or(Ordering::Equal),
                        _ => json_cell_to_string(va)
                            .to_lowercase()
                            .cmp(&json_cell_to_string(vb).to_lowercase()),
                    };
                    if asc {
                        ord
                    } else {
                        ord.reverse()
                    }
                }
            }
        });
    }

    let total_count = props.rows.len();
    let shown_count = visible_rows.len();

    let on_export = {
        let cols = props.columns.clone();
        let rows: Vec<Vec<Value>> = visible_rows.iter().map(|(_, r)| (*r).clone()).collect();
        let filename = props.export_filename.clone();
        let on_notify = props.on_notify.clone();
        Callback::from(move |_| match trigger_csv_download(&filename, &cols, &rows) {
            Ok(_) => {
                if let Some(cb) = &on_notify {
                    cb.emit(format!("Exportado {} ({} filas).", filename, rows.len()));
                }
            }
            Err(e) => {
                if let Some(cb) = &on_notify {
                    cb.emit(format!("Error al exportar CSV: {e}"));
                }
            }
        })
    };

    if props.columns.is_empty() {
        return html! {
            <div class="empty-state">
                { icon_table(22) }
                <div class="empty-state-title">{ "Sin columnas devueltas" }</div>
                <div class="empty-state-desc">{ &props.empty_message }</div>
            </div>
        };
    }

    html! {
        <div class="grid-container">
            <div class="grid-toolbar">
                <div class="row" style="gap: 8px; flex: 1; min-width: 0;">
                    <div class="search-wrap" style="max-width: 240px; width: 100%;">
                        <span class="search-icon">{ icon_search(13) }</span>
                        <input
                            class="input input-sm"
                            type="text"
                            placeholder="Filtrar filas..."
                            value={(*filter_text).clone()}
                            oninput={{
                                let filter_text = filter_text.clone();
                                Callback::from(move |e: InputEvent| {
                                    if let Some(el) = e.target_dyn_into::<HtmlInputElement>() {
                                        filter_text.set(el.value());
                                    }
                                })
                            }}
                        />
                    </div>
                    <span class="muted tabular" style="font-size: 11px; white-space: nowrap;">
                        { if needle.is_empty() {
                            format!("{} filas · {} col.", format_int_commas(total_count as i64), props.columns.len())
                        } else {
                            format!("Mostrando {} de {}", format_int_commas(shown_count as i64), format_int_commas(total_count as i64))
                        } }
                    </span>
                </div>
                <button
                    class="btn btn-sm"
                    disabled={shown_count == 0}
                    onclick={on_export}
                    title="Descargar filas visibles como CSV"
                >
                    { icon_download(12) }
                    <span>{ "Exportar CSV" }</span>
                </button>
            </div>

            { if visible_rows.is_empty() {
                html! {
                    <div class="empty-state" style="flex: 1;">
                        { icon_table(20) }
                        <div class="empty-state-title">
                            { if needle.is_empty() { "Tabla sin resultados" } else { "Sin coincidencias" } }
                        </div>
                        <div class="empty-state-desc">
                            { if needle.is_empty() { props.empty_message.clone() } else { format!("Ninguna fila coincide con \"{}\".", filter_text.trim()) } }
                        </div>
                    </div>
                }
            } else {
                html! {
                    <div class="grid-scroll">
                        <table class="sn-grid">
                            <thead>
                                <tr>
                                    <th class="row-idx-col">{ "#" }</th>
                                    { for props.columns.iter().enumerate().map(|(idx, col)| {
                                        let is_num = numeric_cols.get(idx).copied().unwrap_or(false);
                                        let indicator = match *sort_state {
                                            Some((c, true)) if c == idx => "▲",
                                            Some((c, false)) if c == idx => "▼",
                                            _ => "",
                                        };
                                        let sort_cb = {
                                            let sort_state = sort_state.clone();
                                            Callback::from(move |_| {
                                                let next = match *sort_state {
                                                    Some((c, true)) if c == idx => Some((idx, false)),
                                                    Some((c, false)) if c == idx => None,
                                                    _ => Some((idx, true)),
                                                };
                                                sort_state.set(next);
                                            })
                                        };
                                        let th_cls = if is_num { "sortable num-col" } else { "sortable" };
                                        html! {
                                            <th class={th_cls} onclick={sort_cb} title="Click para ordenar">
                                                <span>{ col }</span>
                                                { if !indicator.is_empty() {
                                                    html! { <span class="sort-indicator">{ indicator }</span> }
                                                } else { html! {} } }
                                            </th>
                                        }
                                    }) }
                                </tr>
                            </thead>
                            <tbody>
                                { for visible_rows.iter().enumerate().map(|(display_idx, (orig_idx, row))| {
                                    html! {
                                        <tr>
                                            <td class="row-idx-col">{ display_idx + 1 }</td>
                                            { for props.columns.iter().enumerate().map(|(col_idx, col_name)| {
                                                let val = row.get(col_idx);
                                                let is_null = val.map(is_json_null).unwrap_or(true);
                                                let is_num = numeric_cols.get(col_idx).copied().unwrap_or(false);
                                                let text = val.map(json_cell_to_string).unwrap_or_else(|| "NULL".to_string());
                                                let is_active = active_cell
                                                    .as_ref()
                                                    .map(|(r, c, _, _)| *r == *orig_idx && *c == col_idx)
                                                    .unwrap_or(false);
                                                let cls = match (is_num, is_active) {
                                                    (true, true) => "num-col cell-active",
                                                    (true, false) => "num-col",
                                                    (false, true) => "cell-active",
                                                    (false, false) => "",
                                                };
                                                let cell_click = {
                                                    let active_cell = active_cell.clone();
                                                    let r = *orig_idx;
                                                    let cname = col_name.clone();
                                                    let t = text.clone();
                                                    Callback::from(move |_| {
                                                        active_cell.set(Some((r, col_idx, cname.clone(), t.clone())));
                                                    })
                                                };
                                                html! {
                                                    <td class={cls} onclick={cell_click} title={text.clone()}>
                                                        { if is_null {
                                                            html! { <span class="cell-null">{ "NULL" }</span> }
                                                        } else {
                                                            html! { { text } }
                                                        } }
                                                    </td>
                                                }
                                            }) }
                                        </tr>
                                    }
                                }) }
                            </tbody>
                        </table>
                    </div>
                }
            } }

            { if let Some((_, _, col_name, full_val)) = (*active_cell).as_ref() {
                let copy_val = full_val.clone();
                let on_notify = props.on_notify.clone();
                let copy_cb = Callback::from(move |_| {
                    copy_text_to_clipboard(&copy_val);
                    if let Some(cb) = &on_notify {
                        cb.emit("Valor copiado al portapapeles.".to_string());
                    }
                });
                html! {
                    <div class="cell-inspector">
                        <span class="badge badge-brand mono" style="padding: 1px 6px; font-size: 10.5px;">{ col_name }</span>
                        <span class="mono truncate" style="flex: 1; color: var(--text);" title={full_val.clone()}>{ full_val }</span>
                        <button class="btn btn-sm btn-ghost" onclick={copy_cb} title="Copiar valor">
                            { icon_copy(12) }
                            <span>{ "Copiar" }</span>
                        </button>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}
