use yew::prelude::*;

use crate::components::icons::{icon_chart_bar, icon_chart_line};
use crate::models::{format_number_compact, LabelValueItem};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ChartKind {
    #[default]
    Bar,
    HorizontalBar,
    Line,
}

#[derive(Properties, PartialEq)]
pub struct ChartProps {
    pub title: String,
    pub data: Vec<LabelValueItem>,
    #[prop_or_default]
    pub kind: ChartKind,
    #[prop_or_default]
    pub subtitle: Option<String>,
    #[prop_or_default]
    pub value_prefix: Option<String>,
    #[prop_or_default]
    pub empty_hint: Option<String>,
    #[prop_or(false)]
    pub bare: bool,
}

#[function_component(SvgChart)]
pub fn svg_chart(props: &ChartProps) -> Html {
    let prefix = props.value_prefix.as_deref().unwrap_or("");

    let body = if props.data.is_empty() {
        html! {
            <div class="empty-state" style="padding: 28px 16px;">
                { if props.kind == ChartKind::Line { icon_chart_line(20) } else { icon_chart_bar(20) } }
                <div class="empty-state-title">{ "Sin datos para graficar" }</div>
                <div class="empty-state-desc">
                    { props.empty_hint.as_deref().unwrap_or("La consulta o tabla seleccionada no contiene datos compatibles para este gráfico.") }
                </div>
            </div>
        }
    } else {
        match props.kind {
            ChartKind::HorizontalBar => render_horizontal_bars(&props.data, prefix),
            ChartKind::Line => render_line_chart(&props.data, prefix),
            ChartKind::Bar => render_vertical_bars(&props.data, prefix),
        }
    };

    if props.bare {
        return body;
    }

    html! {
        <div class="card">
            <div class="card-header">
                <span class="card-title">
                    { if props.kind == ChartKind::Line { icon_chart_line(14) } else { icon_chart_bar(14) } }
                    <span>{ &props.title }</span>
                </span>
                { if let Some(sub) = &props.subtitle {
                    html! { <span class="badge">{ sub }</span> }
                } else {
                    html! { <span class="badge tabular">{ format!("{} items", props.data.len()) }</span> }
                } }
            </div>
            <div class="card-body" style="padding: 12px 14px;">
                { body }
            </div>
        </div>
    }
}

fn render_vertical_bars(data: &[LabelValueItem], prefix: &str) -> Html {
    let max_val = data
        .iter()
        .map(|d| d.value.max(0.0))
        .fold(0.0_f64, f64::max)
        .max(1.0);

    let width = 560.0_f64;
    let height = 225.0_f64;
    let pad_l = 52.0_f64;
    let pad_r = 16.0_f64;
    let pad_t = 22.0_f64;
    let pad_b = 44.0_f64;
    let plot_w = width - pad_l - pad_r;
    let plot_h = height - pad_t - pad_b;
    let n = data.len() as f64;
    let step = plot_w / n.max(1.0);
    let label_stride = if data.len() > 10 { 2 } else { 1 };
    let bar_w = (step * 0.58).clamp(10.0, 54.0);

    html! {
        <svg viewBox={format!("0 0 {} {}", width as i32, height as i32)} style="width: 100%; height: auto; display: block;">
            { for (0..=4).map(|i| {
                let ratio = i as f64 / 4.0;
                let y = pad_t + plot_h * (1.0 - ratio);
                let label = format!("{prefix}{}", format_number_compact(max_val * ratio));
                html! {
                    <g>
                        <line
                            x1={pad_l.to_string()}
                            y1={format!("{y:.1}")}
                            x2={(width - pad_r).to_string()}
                            y2={format!("{y:.1}")}
                            stroke="var(--border)"
                            stroke-dasharray={if i == 0 { "none" } else { "3,3" }}
                            stroke-width="1"
                        />
                        <text
                            x={(pad_l - 8.0).to_string()}
                            y={format!("{:.1}", y + 3.5)}
                            text-anchor="end"
                            font-size="10"
                            fill="var(--text-muted)"
                        >{ label }</text>
                    </g>
                }
            }) }
            { for data.iter().enumerate().map(|(idx, item)| {
                let cx = pad_l + step * (idx as f64 + 0.5);
                let h = plot_h * (item.value.max(0.0) / max_val);
                let x = cx - bar_w / 2.0;
                let y = pad_t + plot_h - h;
                let short_lbl: String = if item.label.chars().count() > 12 {
                    format!("{}…", item.label.chars().take(11).collect::<String>())
                } else {
                    item.label.clone()
                };
                let val_lbl = format!("{prefix}{}", format_number_compact(item.value));
                let tooltip = format!("{}: {val_lbl}", item.label);
                let show_x = idx % label_stride == 0;
                let show_val = data.len() <= 10;
                html! {
                    <g>
                        <title>{ tooltip }</title>
                        <rect
                            x={format!("{x:.1}")}
                            y={format!("{y:.1}")}
                            width={format!("{bar_w:.1}")}
                            height={format!("{:.1}", h.max(1.5))}
                            rx="3"
                            fill="var(--brand)"
                            opacity="0.92"
                        />
                        { if show_val {
                            html! {
                                <text
                                    x={format!("{cx:.1}")}
                                    y={format!("{:.1}", (y - 6.0).max(11.0))}
                                    text-anchor="middle"
                                    font-size="9.5"
                                    font-weight="600"
                                    fill="var(--text-secondary)"
                                >{ val_lbl }</text>
                            }
                        } else { html! {} } }
                        { if show_x {
                            html! {
                                <text
                                    x={format!("{cx:.1}")}
                                    y={(height - 16.0).to_string()}
                                    text-anchor="middle"
                                    font-size="10"
                                    fill="var(--text-muted)"
                                >{ short_lbl }</text>
                            }
                        } else { html! {} } }
                    </g>
                }
            }) }
        </svg>
    }
}

fn render_line_chart(data: &[LabelValueItem], prefix: &str) -> Html {
    let max_val = data
        .iter()
        .map(|d| d.value.max(0.0))
        .fold(0.0_f64, f64::max)
        .max(1.0);

    let width = 560.0_f64;
    let height = 225.0_f64;
    let pad_l = 52.0_f64;
    let pad_r = 20.0_f64;
    let pad_t = 22.0_f64;
    let pad_b = 44.0_f64;
    let plot_w = width - pad_l - pad_r;
    let plot_h = height - pad_t - pad_b;
    let n = data.len();
    let label_stride = ((n as f64) / 7.0).ceil().max(1.0) as usize;
    let base_y = pad_t + plot_h;

    let coords: Vec<(f64, f64)> = data
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let cx = if n <= 1 {
                pad_l + plot_w / 2.0
            } else {
                pad_l + plot_w * (idx as f64 / (n - 1) as f64)
            };
            let cy = pad_t + plot_h * (1.0 - (item.value.max(0.0) / max_val));
            (cx, cy)
        })
        .collect();

    let polyline_points = coords
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");

    let area_path = if coords.len() >= 2 {
        let first_x = coords.first().map(|(x, _)| *x).unwrap_or(pad_l);
        let last_x = coords.last().map(|(x, _)| *x).unwrap_or(pad_l);
        let mut d = format!("M {first_x:.1} {base_y:.1}");
        for (x, y) in &coords {
            d.push_str(&format!(" L {x:.1} {y:.1}"));
        }
        d.push_str(&format!(" L {last_x:.1} {base_y:.1} Z"));
        d
    } else {
        String::new()
    };

    html! {
        <svg viewBox={format!("0 0 {} {}", width as i32, height as i32)} style="width: 100%; height: auto; display: block;">
            <defs>
                <linearGradient id="teinorAreaGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0%" stop-color="var(--brand)" stop-opacity="0.22" />
                    <stop offset="100%" stop-color="var(--brand)" stop-opacity="0.01" />
                </linearGradient>
            </defs>
            { for (0..=4).map(|i| {
                let ratio = i as f64 / 4.0;
                let y = pad_t + plot_h * (1.0 - ratio);
                let label = format!("{prefix}{}", format_number_compact(max_val * ratio));
                html! {
                    <g>
                        <line
                            x1={pad_l.to_string()}
                            y1={format!("{y:.1}")}
                            x2={(width - pad_r).to_string()}
                            y2={format!("{y:.1}")}
                            stroke="var(--border)"
                            stroke-dasharray={if i == 0 { "none" } else { "3,3" }}
                            stroke-width="1"
                        />
                        <text
                            x={(pad_l - 8.0).to_string()}
                            y={format!("{:.1}", y + 3.5)}
                            text-anchor="end"
                            font-size="10"
                            fill="var(--text-muted)"
                        >{ label }</text>
                    </g>
                }
            }) }
            { if !area_path.is_empty() {
                html! { <path d={area_path} fill="url(#teinorAreaGrad)" /> }
            } else { html! {} } }
            { if coords.len() >= 2 {
                html! {
                    <polyline
                        fill="none"
                        stroke="var(--brand)"
                        stroke-width="2.2"
                        stroke-linejoin="round"
                        stroke-linecap="round"
                        points={polyline_points}
                    />
                }
            } else { html! {} } }
            { for data.iter().zip(coords.iter()).enumerate().map(|(idx, (item, (cx, cy)))| {
                let short_lbl: String = item.label.chars().take(10).collect();
                let val_lbl = format!("{prefix}{}", format_number_compact(item.value));
                let tooltip = format!("{}: {val_lbl}", item.label);
                let show_x = idx % label_stride == 0 || idx == n - 1;
                html! {
                    <g>
                        <title>{ tooltip }</title>
                        <circle cx={format!("{cx:.1}")} cy={format!("{cy:.1}")} r="3.6" fill="var(--bg-surface)" stroke="var(--brand)" stroke-width="2" />
                        { if n <= 8 {
                            html! {
                                <text
                                    x={format!("{cx:.1}")}
                                    y={format!("{:.1}", (cy - 9.0).max(11.0))}
                                    text-anchor="middle"
                                    font-size="9.5"
                                    font-weight="600"
                                    fill="var(--text-secondary)"
                                >{ val_lbl }</text>
                            }
                        } else { html! {} } }
                        { if show_x {
                            html! {
                                <text
                                    x={format!("{cx:.1}")}
                                    y={(height - 16.0).to_string()}
                                    text-anchor="middle"
                                    font-size="10"
                                    fill="var(--text-muted)"
                                >{ short_lbl }</text>
                            }
                        } else { html! {} } }
                    </g>
                }
            }) }
        </svg>
    }
}

fn render_horizontal_bars(data: &[LabelValueItem], prefix: &str) -> Html {
    let max_val = data
        .iter()
        .map(|d| d.value.max(0.0))
        .fold(0.0_f64, f64::max)
        .max(1.0);

    html! {
        <div style="display: flex; flex-direction: column; gap: 9px;">
            { for data.iter().map(|item| {
                let pct = ((item.value.max(0.0) / max_val) * 100.0).clamp(1.5, 100.0);
                let val_lbl = format!("{prefix}{}", format_number_compact(item.value));
                html! {
                    <div style="display: grid; grid-template-columns: minmax(90px, 160px) 1fr 76px; align-items: center; gap: 10px;">
                        <span class="truncate" style="font-size: 12px; color: var(--text-secondary);" title={item.label.clone()}>
                            { &item.label }
                        </span>
                        <div style="height: 12px; border-radius: 3px; background: var(--bg-subtle); border: 1px solid var(--border-subtle); overflow: hidden;">
                            <div
                                style={format!("width: {pct:.1}%; height: 100%; background: var(--brand); border-radius: 2px; transition: width 0.2s ease;")}
                                title={format!("{}: {val_lbl}", item.label)}
                            />
                        </div>
                        <span class="mono tabular" style="font-size: 11.5px; font-weight: 600; text-align: right; color: var(--text);">
                            { val_lbl }
                        </span>
                    </div>
                }
            }) }
        </div>
    }
}
