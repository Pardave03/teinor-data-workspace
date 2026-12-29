use yew::prelude::*;

fn svg_icon(size: u32, body: Html) -> Html {
    let s = size.to_string();
    html! {
        <span class="svg-icon" aria-hidden="true">
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width={s.clone()}
                height={s}
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
            >
                { body }
            </svg>
        </span>
    }
}

pub fn teinor_logo(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width={s.clone()}
            height={s}
            viewBox="0 0 32 32"
            style="flex-shrink: 0; display: block;"
            aria-label="TEINOR"
        >
            <rect width="32" height="32" rx="8" fill="var(--brand)" />
            <path
                d="M8.5 10.5h15M16 10.5v11.5M10.5 18.5L16 23l5.5-4.5"
                stroke="#ffffff"
                stroke-width="2.5"
                stroke-linecap="round"
                stroke-linejoin="round"
                fill="none"
            />
        </svg>
    }
}

pub fn icon_home(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M3 10.5 12 3l9 7.5" />
                <path d="M5.5 9.5V20a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1V9.5" />
                <path d="M9.5 21v-6h5v6" />
            </>
        },
    )
}

pub fn icon_worksheet(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
                <path d="M14 2v6h6" />
                <path d="m9.5 13-2 2 2 2" />
                <path d="m14.5 13 2 2-2 2" />
            </>
        },
    )
}

pub fn icon_database(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <ellipse cx="12" cy="5" rx="8" ry="3" />
                <path d="M4 5v14c0 1.66 3.58 3 8 3s8-1.34 8-3V5" />
                <path d="M4 12c0 1.66 3.58 3 8 3s8-1.34 8-3" />
            </>
        },
    )
}

pub fn icon_table(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <rect x="3" y="4" width="18" height="16" rx="2" />
                <path d="M3 10h18" />
                <path d="M9 10v10" />
                <path d="M3 15h18" />
            </>
        },
    )
}

pub fn icon_upload(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                <polyline points="17 8 12 3 7 8" />
                <line x1="12" y1="3" x2="12" y2="15" />
            </>
        },
    )
}

pub fn icon_history(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M3 12a9 9 0 1 0 3-6.7L3 8" />
                <path d="M3 3v5h5" />
                <path d="M12 7v5l3 2" />
            </>
        },
    )
}

pub fn icon_dashboard(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <rect x="3" y="3" width="7" height="9" rx="1" />
                <rect x="14" y="3" width="7" height="5" rx="1" />
                <rect x="14" y="12" width="7" height="9" rx="1" />
                <rect x="3" y="16" width="7" height="5" rx="1" />
            </>
        },
    )
}

pub fn icon_play(size: u32) -> Html {
    let s = size.to_string();
    html! {
        <span class="svg-icon" aria-hidden="true">
            <svg xmlns="http://www.w3.org/2000/svg" width={s.clone()} height={s} viewBox="0 0 24 24" fill="currentColor">
                <path d="M6.5 4.8a1 1 0 0 1 1.52-.85l11.2 7.2a1 1 0 0 1 0 1.7l-11.2 7.2a1 1 0 0 1-1.52-.85z" />
            </svg>
        </span>
    }
}

pub fn icon_download(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                <polyline points="7 10 12 15 17 10" />
                <line x1="12" y1="15" x2="12" y2="3" />
            </>
        },
    )
}

pub fn icon_copy(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <rect x="9" y="9" width="11" height="11" rx="2" />
                <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
            </>
        },
    )
}

pub fn icon_search(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <circle cx="11" cy="11" r="7" />
                <path d="m20 20-3.5-3.5" />
            </>
        },
    )
}

pub fn icon_refresh(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
                <path d="M3 3v5h5" />
                <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" />
                <path d="M16 16h5v5" />
            </>
        },
    )
}

pub fn icon_plus(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M12 5v14" />
                <path d="M5 12h14" />
            </>
        },
    )
}

pub fn icon_close(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M18 6 6 18" />
                <path d="m6 6 12 12" />
            </>
        },
    )
}

pub fn icon_chevron_right(size: u32) -> Html {
    svg_icon(
        size,
        html! { <path d="m9 18 6-6-6-6" /> },
    )
}

pub fn icon_chevron_down(size: u32) -> Html {
    svg_icon(
        size,
        html! { <path d="m6 9 6 6 6-6" /> },
    )
}

pub fn icon_panel_left(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <rect x="3" y="4" width="18" height="16" rx="2" />
                <path d="M9 4v16" />
            </>
        },
    )
}

pub fn icon_sun(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <circle cx="12" cy="12" r="4" />
                <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" />
            </>
        },
    )
}

pub fn icon_moon(size: u32) -> Html {
    svg_icon(
        size,
        html! { <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" /> },
    )
}

pub fn icon_check(size: u32) -> Html {
    svg_icon(
        size,
        html! { <polyline points="20 6 9 17 4 12" /> },
    )
}

pub fn icon_alert(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <circle cx="12" cy="12" r="9" />
                <line x1="12" y1="8" x2="12" y2="12" />
                <line x1="12" y1="16" x2="12.01" y2="16" />
            </>
        },
    )
}

pub fn icon_columns(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <rect x="3" y="4" width="18" height="16" rx="2" />
                <path d="M9 4v16M15 4v16" />
            </>
        },
    )
}

pub fn icon_chart_bar(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M3 3v18h18" />
                <rect x="7" y="11" width="3" height="6" rx="0.5" />
                <rect x="12" y="7" width="3" height="10" rx="0.5" />
                <rect x="17" y="13" width="3" height="4" rx="0.5" />
            </>
        },
    )
}

pub fn icon_chart_line(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M3 3v18h18" />
                <path d="m7 15 4-4 3 3 5-6" />
            </>
        },
    )
}

pub fn icon_trash(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M3 6h18" />
                <path d="M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2" />
                <path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6" />
            </>
        },
    )
}

pub fn icon_file_csv(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
                <path d="M14 2v6h6" />
                <path d="M8 13h8M8 17h5" />
            </>
        },
    )
}

pub fn icon_arrow_right(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M5 12h14" />
                <path d="m13 6 6 6-6 6" />
            </>
        },
    )
}

pub fn icon_bookmark(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <path d="M19 21 12 16 5 21V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z" />
        },
    )
}

pub fn icon_layers(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <polygon points="12 2 2 7 12 12 22 7 12 2" />
                <polyline points="2 12 12 17 22 12" />
                <polyline points="2 17 12 22 22 17" />
            </>
        },
    )
}

pub fn icon_edit(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7" />
                <path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z" />
            </>
        },
    )
}

pub fn icon_folder(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
        },
    )
}

pub fn icon_folder_plus(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
                <path d="M12 11v6" />
                <path d="M9 14h6" />
            </>
        },
    )
}

pub fn icon_save(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z" />
                <polyline points="17 21 17 13 7 13 7 21" />
                <polyline points="7 3 7 8 15 8" />
            </>
        },
    )
}

pub fn icon_clock(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <circle cx="12" cy="12" r="9" />
                <polyline points="12 7 12 12 15.5 14" />
            </>
        },
    )
}

pub fn icon_flow(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <rect x="4" y="4" width="6" height="6" rx="1" />
                <rect x="14" y="14" width="6" height="6" rx="1" />
                <path d="M10 7h3a2 2 0 0 1 2 2v5" />
            </>
        },
    )
}

pub fn icon_gear(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <circle cx="12" cy="12" r="3" />
                <path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.93 4.93l2.12 2.12M16.95 16.95l2.12 2.12M4.93 19.07l2.12-2.12M16.95 7.05l2.12-2.12" />
            </>
        },
    )
}

pub fn icon_more(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <circle cx="5" cy="12" r="1" fill="currentColor" />
                <circle cx="12" cy="12" r="1" fill="currentColor" />
                <circle cx="19" cy="12" r="1" fill="currentColor" />
            </>
        },
    )
}

pub fn icon_sort(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M4 6h16" />
                <path d="M7 12h10" />
                <path d="M10 18h4" />
            </>
        },
    )
}

pub fn icon_focus(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M4 9V4h5" />
                <path d="M20 9V4h-5" />
                <path d="M4 15v5h5" />
                <path d="M20 15v5h-5" />
            </>
        },
    )
}

pub fn icon_bars(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <path d="M4 20V10" />
                <path d="M10 20V4" />
                <path d="M16 20v-7" />
                <path d="M22 20H2" />
            </>
        },
    )
}

pub fn icon_user(size: u32) -> Html {
    svg_icon(
        size,
        html! {
            <>
                <circle cx="12" cy="8" r="3" />
                <path d="M5 20c0-3.5 3-6 7-6s7 2.5 7 6" />
            </>
        },
    )
}

