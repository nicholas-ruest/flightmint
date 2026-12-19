#![forbid(unsafe_code)]
use probe_contract::Flight;
use serde::Serialize;
use sha2::{Digest, Sha256};
pub fn digest(f: &Flight) -> Result<String, String> {
    let bytes = serde_json::to_vec(f).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    h.update(b"flightmint:receipt:v1");
    h.update(bytes);
    Ok(format!("{:x}", h.finalize()))
}

#[derive(Serialize)]
struct PlanEvidence<'a> {
    flight: &'a Flight,
    rehearsal_findings: &'a [String],
    integrations: &'a [String],
    integration_ablations: &'a std::collections::BTreeMap<String, f64>,
    checkpoint: &'a str,
}

/// Binds every Rust-owned input that makes an exported flight reproducible.
pub fn digest_plan(
    flight: &Flight,
    rehearsal_findings: &[String],
    integrations: &[String],
    integration_ablations: &std::collections::BTreeMap<String, f64>,
    checkpoint: &str,
) -> Result<String, String> {
    let bytes = serde_json::to_vec(&PlanEvidence {
        flight,
        rehearsal_findings,
        integrations,
        integration_ablations,
        checkpoint,
    })
    .map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    hasher.update(b"flightmint:plan-receipt:v2");
    hasher.update(bytes);
    Ok(format!("{:x}", hasher.finalize()))
}
pub fn short(d: &str) -> Result<&str, &'static str> {
    d.get(..12)
        .filter(|_| d.len() == 64)
        .ok_or("invalid receipt digest")
}

/// Aggregate root for the receipt-ledger bounded context.
#[derive(Debug, Default)]
pub struct ReceiptLedger {
    entries: std::collections::BTreeMap<String, String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReceiptEvent {
    Appended(String),
    Duplicate(String),
    Conflict(String),
}
pub trait ReceiptPort {
    fn append(&mut self, release: &str, digest: &str) -> Result<(), String>;
}
impl ReceiptLedger {
    pub fn record(&mut self, release: &str, flight: &Flight) -> Result<ReceiptEvent, String> {
        let d = digest(flight)?;
        match self.entries.get(release) {
            Some(existing) if existing == &d => Ok(ReceiptEvent::Duplicate(d)),
            Some(_) => Err("receipt conflict for immutable release".into()),
            None => {
                self.entries.insert(release.into(), d.clone());
                Ok(ReceiptEvent::Appended(d))
            }
        }
    }
    pub fn get(&self, release: &str) -> Option<&str> {
        self.entries.get(release).map(String::as_str)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_digest_rejects() {
        assert!(short("abc").is_err())
    }
    #[test]
    fn conflicting_receipt_does_not_overwrite_ledger() {
        let mut ledger = ReceiptLedger::default();
        let mut flight = Flight {
            release_id: "r".into(),
            probes: vec![],
            minutes: 0,
            unexplained_share: 1.0,
            verdict: probe_contract::Verdict::Abstain,
            reasons: vec![],
        };
        ledger.record("r", &flight).unwrap();
        let original = ledger.get("r").unwrap().to_string();
        flight.minutes = 1;
        assert!(ledger.record("r", &flight).is_err());
        assert_eq!(ledger.get("r"), Some(original.as_str()));
    }
}
