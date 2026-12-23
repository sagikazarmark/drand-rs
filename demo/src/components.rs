use dioxus::prelude::*;
use drand::{
    Schedule,
    client::{Clock, SystemClock},
};
use gloo_timers::future::TimeoutFuture;
use wasm_bindgen_futures::JsFuture;

#[component]
pub fn Header() -> Element {
    rsx! {
        document::Script { {r#"
            const root = document.documentElement;
            root.dataset.theme = matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
            try { root.dataset.theme = localStorage.getItem('demo-theme') || root.dataset.theme; } catch {}
        "#} }
        header {
            nav { class: "wrap",
                a { class: "brand", href: "/",
                    img { src: asset!("/assets/mark.svg"), width: 34, height: 34, alt: "" }
                    "drand-rs"
                }
                a { href: "https://docs.rs/drand", "Docs" Icon { name: "external" } }
                a { href: "https://github.com/sagikazarmark/drand-rs",
                    aria_label: "GitHub",
                    svg { view_box: "0 0 24 24", fill: "currentColor", width: 19, height: 19, "aria-hidden": "true",
                        path { d: "M12 .5C5.37.5 0 5.78 0 12.29c0 5.2 3.44 9.6 8.2 11.16.6.1.82-.25.82-.56v-2c-3.34.72-4.04-1.6-4.04-1.6-.55-1.36-1.33-1.72-1.33-1.72-1.09-.73.08-.72.08-.72 1.2.08 1.84 1.21 1.84 1.21 1.07 1.8 2.8 1.28 3.49.98.1-.77.42-1.28.76-1.58-2.67-.3-5.47-1.31-5.47-5.84 0-1.29.47-2.34 1.24-3.17-.13-.3-.54-1.5.12-3.16 0 0 1.01-.32 3.3 1.21a11.6 11.6 0 0 1 6 0c2.28-1.53 3.29-1.21 3.29-1.21.66 1.64.25 2.86.12 3.16.77.83 1.23 1.88 1.23 3.17 0 4.54-2.81 5.53-5.49 5.83.43.36.81 1.09.81 2.2v3.26c0 .31.21.67.82.56A11.8 11.8 0 0 0 24 12.29C24 5.78 18.63.5 12 .5z" }
                    }
                    span { class: "hidden sm:inline", "GitHub" }
                }
                button {
                    class: "btn btn-ghost btn-circle btn-sm", aria_label: "Toggle light and dark theme",
                    onclick: move |_| {
                        let _ = document::eval(r#"
                            const root = document.documentElement;
                            root.dataset.theme = root.dataset.theme === 'dark' ? 'light' : 'dark';
                            try { localStorage.setItem('demo-theme', root.dataset.theme); } catch {}
                        "#);
                    },
                    Icon { name: "moon" }
                    Icon { name: "sun" }
                }
            }
        }
    }
}

#[component]
pub fn Icon(name: &'static str) -> Element {
    let path = match name {
        "external" => "M6 18 18 6M6 6h12v12",
        "copy" => "M9 9h12v12H9zM5 15H3V3h12v2",
        "check" => "M4 13l5 5L20 6",
        "error" => "M6 6l12 12M6 18 18 6",
        "search" => "M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0M15 15l6 6",
        "shield" => "M12 2c3 2 6 3 8 3v7q0 6-8 10-8-4-8-10V5q4-1 8-3M8.5 12l2.5 2.5 5-5",
        "code" => "m7 6-6 6 6 6M17 6l6 6-6 6M14 3l-4 18",
        "globe" => "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0M2 12h20M12 2q-9 10 0 20 9-10 0-20",
        "pause" => "M6 5h3v14H6zM15 5h3v14h-3z",
        "play" => "M6 4v16l13-8z",
        "arrow" => "M4 12h16m-6-6 6 6-6 6",
        "reset" => "M3 11a9 9 0 1 1 2 7M3 4v7h7",
        "moon" => "M21 13A9 9 0 0 1 11 3a9 9 0 1 0 10 10Z",
        "sun" => {
            "M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1"
        }
        _ => "",
    };
    rsx! {
        svg {
            class: "icon {name}", view_box: "0 0 24 24", "aria-hidden": "true",
            fill: "none", stroke: "currentColor", stroke_width: 1.9,
            stroke_linecap: "round", stroke_linejoin: "round",
            path { d: path }
        }
    }
}

#[component]
pub fn CopyButton(text: String, label: &'static str) -> Element {
    let mut feedback = use_signal(|| None);
    let (icon, title) = match feedback() {
        Some(true) => ("check", "Copied"),
        Some(false) => ("error", "Copy failed"),
        None => ("copy", "Copy"),
    };
    rsx! {
        button {
            class: "btn btn-ghost btn-sm btn-square", r#type: "button",
            aria_label: "{title} {label}", title: "{title} {label}",
            onclick: move |_| {
                let text = text.clone();
                async move {
                    let window = web_sys::window().unwrap();
                    let ok = window.is_secure_context() && JsFuture::from(
                        window.navigator().clipboard().write_text(&text)
                    ).await.is_ok();
                    feedback.set(Some(ok));
                    TimeoutFuture::new(1500).await;
                    feedback.set(None);
                }
            },
            Icon { name: icon }
        }
    }
}

#[component]
pub fn Countdown(schedule: Schedule, round: u64) -> Element {
    let due = schedule.round_time(round + 1).unwrap();
    let remaining = move || {
        due.saturating_duration_since(SystemClock.now())
            .as_secs_f32()
    };
    let mut left = use_signal(remaining);
    use_future(move || async move {
        while remaining() > 0.0 {
            TimeoutFuture::new(100).await;
            left.set(remaining());
        }
    });
    let progress = 100.0 * left() / schedule.period().as_secs_f32();
    rsx! {
        span { class: "live", "Live" }
        span { class: "countdown-label",
            span { class: "timer", style: "--progress: {progress}%" }
            if left() > 0.0 { "Next round in {left().ceil()}s" } else { "Verifying…" }
        }
    }
}

/// One square per bit, read left-to-right, most significant bit first.
#[component]
pub fn BitMap(bytes: Option<[u8; 32]>) -> Element {
    rsx! {
        div { class: "visual", aria_hidden: "true",
            div { class: "bits",
                for byte in bytes.unwrap_or_default() {
                    for bit in (0..8).rev() {
                        i { class: if byte & (1 << bit) != 0 { "on" } }
                    }
                }
            }
        }
    }
}
