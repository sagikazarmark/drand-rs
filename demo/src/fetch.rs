use drand::{
    ChainInfo, VerifiedBeacon,
    client::{Client, Error},
};
use std::time::Duration;

pub async fn fetch(chain: ChainInfo, round: u64) -> Result<VerifiedBeacon, Error> {
    let client = Client::builder(chain).build()?;
    // Retry this exact round while the relays catch up.
    client.wait_for(round, Duration::from_secs(8)).await
}
