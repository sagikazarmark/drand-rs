use dioxus::prelude::*;
use drand::{
    Beacon, ChainInfo, Schedule, UnixTime, VerifiedBeacon, Verifier,
    client::{Clock, SystemClock},
};
use gloo_timers::future::TimeoutFuture;

use crate::fetch::fetch;

#[derive(Clone, Copy, PartialEq)]
pub enum View {
    Live,
    Round(u64),
    Sample,
}

pub fn parse_round(input: &str, schedule: Schedule, now: UnixTime) -> Result<u64, &'static str> {
    let round = input.trim().parse::<u64>().unwrap_or(0);
    if round == 0 {
        Err("Enter a whole round number starting at 1.")
    } else if round >= schedule.round_after(now) {
        Err("That round hasn’t been published yet.")
    } else {
        Ok(round)
    }
}

// An explicit offline option when the relays are unreachable. Verify these
// fixtures exactly as we would any other untrusted beacon.
fn sample(chain: &ChainInfo) -> VerifiedBeacon {
    let json = match chain.beacon_id() {
        "quicknet" => include_str!("../../crates/drand/tests/data/quicknet-1000-v2.json"),
        _ => include_str!("../../crates/drand/tests/data/default-1000000-v2.json"),
    };
    let beacon: Beacon = serde_json::from_str(json).expect("bundled beacon");
    Verifier::new(chain)
        .and_then(|v| v.verify_round(beacon.round, &beacon))
        .expect("valid bundled beacon")
}

/// Changing the view cancels both the in-flight request and the live timer.
pub fn use_feed(chain: ChainInfo, view: Signal<View>) -> Option<Result<VerifiedBeacon, u64>> {
    let mut result = use_signal(|| None);
    use_resource(move || {
        let chain = chain.clone();
        let selection = view();
        async move {
            match selection {
                View::Sample => {
                    result.set(Some(Ok(sample(&chain))));
                    return;
                }
                View::Round(n) => {
                    // Pin the exact displayed beacon on pause or signature edit.
                    if matches!(&*result.peek(), Some(Ok(b)) if b.round() == n) {
                        return;
                    }
                }
                View::Live => {}
            }

            result.set(None);
            let schedule = chain.schedule();
            loop {
                let round = match selection {
                    View::Round(n) => n,
                    _ => schedule.round_at(SystemClock.now()).unwrap_or(1),
                };
                let beacon = fetch(chain.clone(), round).await;
                let failed = beacon.is_err();
                result.set(Some(beacon.map_err(|_| round)));
                if selection != View::Live {
                    return;
                }
                if failed {
                    TimeoutFuture::new(3000).await;
                } else {
                    // Re-read the clock after sleep to catch up after a suspended tab.
                    let due = schedule.round_time(round + 1).unwrap();
                    let wait = due.saturating_duration_since(SystemClock.now());
                    TimeoutFuture::new(wait.as_millis() as u32 + 250).await;
                }
            }
        }
    });
    result()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verify::verify;
    use drand::chains;

    #[test]
    fn lookup_stops_at_the_last_due_round() {
        let schedule = chains::quicknet().schedule();
        let now = schedule.round_time(42).unwrap();
        assert_eq!(parse_round(" 42 ", schedule, now), Ok(42));
        for invalid in ["", "0", "43", "-1", "3.14", "18446744073709551615"] {
            assert!(parse_round(invalid, schedule, now).is_err());
        }
    }

    #[test]
    fn editor_replays_both_chains_and_checks_previous_signature() {
        for chain in [chains::quicknet(), chains::default()] {
            let original = sample(&chain);
            let beacon = original.beacon();
            let previous = beacon.previous_signature.as_ref().map(hex::encode);
            let signature = hex::encode(&beacon.signature);
            let check = |n, prev| verify(&chain, n, &signature, prev);
            assert_eq!(
                check(beacon.round, previous.as_deref()),
                Ok(original.clone())
            );
            assert!(check(beacon.round + 1, previous.as_deref()).is_err());
            if previous.is_some() {
                assert!(check(beacon.round, None).is_err());
            }
        }
    }
}
