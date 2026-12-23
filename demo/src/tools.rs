use dioxus::prelude::*;
use dioxus_code::{Code, CodeTheme, Theme, code};
use drand::{ChainInfo, VerifiedBeacon};

use crate::{
    components::{CopyButton, Icon},
    feed::View,
    verify::verify,
};

#[component]
pub fn Tools(chain: ChainInfo, beacon: Option<VerifiedBeacon>, view: Signal<View>) -> Element {
    let mut source = use_signal(|| false);
    rsx! {
        section { class: "panel tools", aria_label: "Developer tools",
            div { class: "switches",
                button { aria_pressed: !source(), onclick: move |_| source.set(false),
                    Icon { name: "shield" } "Signature verifier"
                }
                button { aria_pressed: source(), onclick: move |_| source.set(true),
                    Icon { name: "code" } "Rust examples"
                }
            }
            div { hidden: source(),
                if let Some(b) = beacon {
                    Editor { key: "{b.round()}", chain, beacon: b, view }
                } else {
                    p { class: "p-6", "Load a beacon to test its signature." }
                }
            }
            if source() {
                Examples {}
            }
        }
    }
}

#[component]
fn Editor(chain: ChainInfo, beacon: VerifiedBeacon, mut view: Signal<View>) -> Element {
    let round = beacon.round();
    let original = hex::encode(&beacon.beacon().signature);
    let previous = beacon.beacon().previous_signature.as_ref().map(hex::encode);
    let mut signature = use_signal(|| original.clone());
    let mut verdict = use_signal(|| None);
    let mut pin = move || {
        if view() == View::Live {
            view.set(View::Round(round));
        }
    };
    rsx! {
        form {
            class: "editor",
            onsubmit: move |event| {
                event.prevent_default();
                pin();
                let result = verify(&chain, round, signature().trim(), previous.as_deref());
                verdict.set(Some(result.map(|_| ())));
            },
            p { "Change a digit, then verify the signature against the network’s public key. Editing pauses live updates." }
            div { class: "field-head",
                label { r#for: "signature", "BLS signature" }
                CopyButton { text: signature(), label: "signature" }
            }
            textarea {
                class: "textarea", id: "signature", spellcheck: false, maxlength: 256,
                rows: if original.len() > 96 { 4 } else { 2 },
                value: signature(),
                onfocus: move |_| pin(),
                oninput: move |event| {
                    signature.set(event.value());
                    verdict.set(None);
                }
            }
            if let Some(prev) = beacon.beacon().previous_signature.as_ref().map(hex::encode) {
                details {
                    summary { "Previous signature" }
                    code { "{prev}" }
                }
            }
            div { class: "actions",
                button { class: "btn btn-primary", r#type: "submit",
                    Icon { name: "shield" } "Verify signature"
                }
                button {
                    class: "btn btn-ghost", r#type: "button",
                    onclick: move |_| {
                        signature.set(original.clone());
                        verdict.set(None);
                    },
                    Icon { name: "reset" } "Reset"
                }
                div { role: "status",
                    match verdict() {
                        Some(Ok(())) => rsx! { span { class: "success", "Valid signature for round #{round}." } },
                        Some(Err(error)) => rsx! { span { class: "failure", "Verification failed: {error}." } },
                        None => rsx! {},
                    }
                }
            }
        }
    }
}

#[component]
fn Examples() -> Element {
    let theme = CodeTheme::system(Theme::GITHUB_LIGHT, Theme::TOKYO_NIGHT);
    rsx! {
        div { class: "examples",
            p {
                "The Rust functions running on this page. Enable the "
                code { "reqwest" }
                " feature and pass "
                code { "drand::chains::quicknet()" }
                " or "
                code { "drand::chains::default()" }
                " as the chain."
            }
            div { class: "field-head",
                h3 { "Fetch a verified beacon" }
                CopyButton { text: include_str!("fetch.rs"), label: "fetch example" }
            }
            Code { src: code!("src/fetch.rs"), theme }
            div { class: "field-head",
                h3 { "Verify a signature locally" }
                CopyButton { text: include_str!("verify.rs"), label: "verification example" }
            }
            Code { src: code!("src/verify.rs"), theme }
        }
    }
}
