use yew::prelude::*;

use crate::models::{format_number_compact, LabelValueItem};

#[derive(Properties, PartialEq)]
pub struct ChartProps {
    pub title: String,
    pub data: Vec<LabelValueItem>,
    #[prop_or(false)]
    pub line_mode: bool,
}

#[function_component(SvgChart)]
pub fn svg_chart(props: &ChartProps) -> Html {
    if props.data.is_empty() {
        return html! {
            <div class="card">
                <div class="card-header"><span>{ &props.title }</span></div>
                <div class="card-body" style="color: var(--text-muted); font-size: 12.5px;">
                    { "Sin datos suficientes para graficar." }
                </div>
            </div>
        };
    }

    let max_val = props
        .data
        .iter()
        .map(|d| d.value.max(0.0))
        .fold(0.0_f64, f64::max)
        .max(1.0);

    let width = 520.0_f64;
    let height = 215.0_f64;
    let pad_l = 44.0_f64;
    let pad_r = 16.0_f64;
    let pad_t = 22.0_f64;
    let pad_b = 42.0_f64;
    let plot_w = width - pad_l - pad_r;
    let plot_h = height - pad_t - pad_b;
    let n = props.data.len() as f64;
    let step = plot_w / n.max(1.0);

    let grid_lines = (0..=3).map(|i| {
        let ratio = i as f64 / 3.0;
        let y = pad_t + plot_h * (1.0 - ratio);
        let label = format_number_compact(max_val * ratio);
        html! {
            <g>
                <line x1={pad_l.to_string()} y1={format!("{y:.1}")} x2={(width - pad_r).to_string()} y2={format!("{y:.1}")} stroke="var(--border)" stroke-dasharray="3,3" stroke-width="1" />
                <text x={(pad_l - 6.0).to_string()} y={format!("{:.1}", y + 3.5)} text-anchor="end" font-size="10" fill="var(--text-muted)">{ label }</text>
            </g>
        }
    });

    let content = if props.line_mode {
        let mut points = String::new();
        let mut circles = Vec::new();
        for (idx, item) in props.data.iter().enumerate() {
            let cx = pad_l + step * (idx as f64 + 0.5);
            let cy = pad_t + plot_h * (1.0 - (item.value.max(0.0) / max_val));
            if !points.is_empty() {
                points.push(' ');
            }
            points.push_str(&format!("{cx:.1},{cy:.1}"));
            let short_lbl: String = item.label.chars().take(10).collect();
            let val_lbl = format_number_compact(item.value);
            circles.push(html! {
                <g>
                    <circle cx={format!("{cx:.1}")} cy={format!("{cy:.1}")} r="4" fill="var(--brand)" />
                    <text x={format!("{cx:.1}")} y={format!("{:.1}", cy - 8.0)} text-anchor="middle" font-size="9.5" fill="var(--text-secondary)">{ val_lbl }</text>
                    <text x={format!("{cx:.1}")} y={(height - 14.0).to_string()} text-anchor="middle" font-size="10" fill="var(--text-muted)">{ short_lbl }</text>
                </g>
            });
        }
        html! {
            <g>
                <polyline fill="none" stroke="var(--brand)" stroke-width="2.4" points={points} />
                { for circles }
            </g>
        }
    } else {
        let bar_w = (step * 0.56).clamp(14.0, 56.0);
        let bars = props.data.iter().enumerate().map(|(idx, item)| {
            let cx = pad_l + step * (idx as f64 + 0.5);
            let h = plot_h * (item.value.max(0.0) / max_val);
            let x = cx - bar_w / 2.0;
            let y = pad_t + plot_h - h;
            let short_lbl: String = item.label.chars().take(12).collect();
            let val_lbl = format_number_compact(item.value);
            html! {
                <g>
                    <rect x={format!("{x:.1}")} y={format!("{y:.1}")} width={format!("{bar_w:.1}")} height={format!("{h:.1}")} rx="4" fill="var(--brand)" opacity="0.9" />
                    <text x={format!("{cx:.1}")} y={format!("{:.1}", (y - 5.0).max(11.0))} text-anchor="middle" font-size="9.5" fill="var(--text-secondary)">{ val_lbl }</text>
                    <text x={format!("{cx:.1}")} y={(height - 14.0).to_string()} text-anchor="middle" font-size="10" fill="var(--text-muted)">{ short_lbl }</text>
                </g>
            }
        });
        html! { <g>{ for bars }</g> }
    };

    html! {
        <div class="card">
            <div class="card-header">
                <span>{ &props.title }</span>
                <span class="pill pill-muted">{ format!("{} items · SVG Rust", props.data.len()) }</span>
            </div>
            <div class="card-body" style="padding: 12px;">
                <svg viewBox={format!("0 0 {} {}", width as i32, height as i32)} style="width: 100%; height: auto; display: block;">
                    { for grid_lines }
                    { content }
                </svg>
            </div>
        </div>
    }
}
