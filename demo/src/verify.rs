use drand::{Beacon, ChainInfo, Error, VerifiedBeacon, Verifier};

pub fn verify(
    chain: &ChainInfo,
    round: u64,
    signature: &str,
    previous: Option<&str>,
) -> Result<VerifiedBeacon, Error> {
    let beacon = Beacon::from_hex(round, signature, previous)?;
    Verifier::new(chain)?.verify_round(round, &beacon)
}
