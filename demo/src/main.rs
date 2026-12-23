//! Browser-only drand explorer. All verification runs in the local wasm client.
mod components;
mod feed;
mod fetch;
mod tools;
mod verify;

use components::{BitMap, CopyButton, Countdown, Header, Icon};
use dioxus::prelude::*;
use drand::{
    ChainInfo, VerifiedBeacon, chains,
    client::{Clock, SystemClock},
};
use feed::{View, parse_round, use_feed};
use tools::Tools;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut network = use_signal(|| "quicknet");
    let chain = match network() {
        "quicknet" => chains::quicknet(),
        _ => chains::default(),
    };
    rsx! {
        document::Title { "Randomness explorer · drand-rs" }
        document::Stylesheet { href: asset!("/assets/style.css") }
        document::Link { rel: "icon", href: asset!("/assets/mark.svg") }
        Header {}
        main { class: "wrap", id: "main-content",
            div { class: "intro",
                div {
                    h1 { "Randomness explorer" }
                    p { "Explore public randomness from drand, verified in your browser with Rust and WebAssembly." }
                }
                label { class: "network",
                    Icon { name: "globe" }
                    select {
                        class: "select", aria_label: "Network",
                        value: network(),
                        onchange: move |event| network.set(if event.value() == "default" { "default" } else { "quicknet" }),
                        option { value: "quicknet", "Quicknet · 3s" }
                        option { value: "default", "Default · 30s" }
                    }
                }
            }
            {rsx! { Explorer { key: "{network()}", chain } }}
        }
        footer { class: "wrap",
            span { "Powered by " a { href: "https://drand.love", "drand" } }
            a { href: "https://github.com/sagikazarmark/drand-rs/tree/main/demo",
                "Demo source" Icon { name: "external" }
            }
        }
    }
}

#[component]
fn Explorer(chain: ChainInfo) -> Element {
    let mut view = use_signal(|| View::Live);
    let mut input = use_signal(String::new);
    let mut problem = use_signal(|| None::<&'static str>);
    let schedule = chain.schedule();
    let result = use_feed(chain.clone(), view);
    let beacon = result.as_ref().and_then(|r| r.as_ref().ok()).cloned();
    let mut select = move |next| {
        problem.set(None);
        input.set(String::new());
        view.set(next);
    };

    rsx! {
        section { class: "panel", aria_label: "Beacon",
            div { class: "beacon",
                div { class: "readout",
                    if let Some(ref b) = beacon {
                        div { class: "feed-status",
                            match view() {
                                View::Live => rsx! {
                                    Countdown { key: "{b.round()}", schedule, round: b.round() }
                                },
                                View::Round(_) => rsx! { span { "Fixed round" } },
                                View::Sample => rsx! { span { "Offline sample" } },
                            }
                        }
                        Readout { beacon: b.clone() }
                    } else if let Some(Err(round)) = result {
                        h2 { "Round #{round} unavailable" }
                        p { role: "alert", "No relay returned a verified beacon."
                            if view() == View::Live { " Retrying automatically." }
                        }
                        div { class: "flex flex-wrap gap-2 mt-4",
                            button { class: "btn", onclick: move |_| select(view()), "Retry" }
                            button { class: "btn", onclick: move |_| select(View::Sample), "Open offline sample" }
                        }
                    } else {
                        p { class: "flex items-center gap-3", role: "status",
                            span { class: "loading loading-spinner" }
                            "Fetching and verifying beacon…"
                        }
                    }
                }
                BitMap { bytes: beacon.as_ref().map(|b| *b.randomness()) }
            }
            div { class: "toolbar",
                form {
                    onsubmit: move |event| {
                        event.prevent_default();
                        match parse_round(&input(), schedule, SystemClock.now()) {
                            Ok(round) => select(View::Round(round)),
                            Err(message) => problem.set(Some(message)),
                        }
                    },
                    label { class: "input",
                        Icon { name: "search" }
                        input {
                            aria_label: "Round number", placeholder: "Enter round number",
                            inputmode: "numeric", maxlength: 20, value: input(),
                            oninput: move |event| {
                                input.set(event.value());
                                problem.set(None);
                            }
                        }
                    }
                    button { class: "btn btn-primary", r#type: "submit",
                        "Look up" Icon { name: "arrow" }
                    }
                }
                if view() != View::Live {
                    button { class: "btn btn-ghost", onclick: move |_| select(View::Live),
                        Icon { name: "play" } "Go live"
                    }
                } else if let Some(round) = beacon.as_ref().map(VerifiedBeacon::round) {
                    button { class: "btn btn-ghost", onclick: move |_| select(View::Round(round)),
                        Icon { name: "pause" } "Pause live"
                    }
                }
            }
            if let Some(message) = problem() {
                p { class: "issue", role: "alert", "{message}" }
            }
        }
        Tools { chain, beacon, view }
    }
}

#[component]
fn Readout(beacon: VerifiedBeacon) -> Element {
    let hex = hex::encode(beacon.randomness());
    rsx! {
        div { class: "round",
            h2 { "Round #{beacon.round()}" }
            span { class: "verified", Icon { name: "shield" } "Verified" }
        }
        div { class: "caption", "Randomness" span { "256 bits" } }
        div { class: "digest",
            code { "{&hex[..32]}" br {} "{&hex[32..]}" }
            CopyButton { text: hex.clone(), label: "randomness" }
        }
    }
}
