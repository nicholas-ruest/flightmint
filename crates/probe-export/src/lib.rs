#![forbid(unsafe_code)]
use probe_contract::{Flight, Verdict};
use serde::Serialize;
#[derive(Serialize)]
struct Pack<'a> {
    schema: &'static str,
    receipt: String,
    flight: &'a Flight,
    rehearsal_findings: &'a [String],
    integrations: &'a [String],
    integration_ablations: &'a std::collections::BTreeMap<String, f64>,
    checkpoint: &'a str,
}
pub fn pack(f: &Flight) -> Result<String, String> {
    pack_state(
        f,
        &[],
        &[],
        &std::collections::BTreeMap::new(),
        "legacy-flight-only",
    )
}

pub fn pack_state(
    f: &Flight,
    rehearsal_findings: &[String],
    integrations: &[String],
    integration_ablations: &std::collections::BTreeMap<String, f64>,
    checkpoint: &str,
) -> Result<String, String> {
    if f.verdict == Verdict::Abstain {
        return Err("abstained flights cannot export".into());
    };
    let receipt = probe_receipt::digest_plan(
        f,
        rehearsal_findings,
        integrations,
        integration_ablations,
        checkpoint,
    )?;
    serde_json::to_string_pretty(&Pack {
        schema: "flightmint.flight-pack/v1",
        receipt,
        flight: f,
        rehearsal_findings,
        integrations,
        integration_ablations,
        checkpoint,
    })
    .map_err(|e| e.to_string())
}

/// Aggregate root for the pack-export bounded context.
#[derive(Debug, Clone)]
pub struct ExportPack {
    pub file_name: String,
    pub json: String,
    pub content_type: &'static str,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportEvent {
    PackReady { bytes: usize },
    ExportBlocked,
}
pub trait ExportPort {
    fn write(&mut self, name: &str, bytes: &[u8]) -> Result<(), String>;
}
impl ExportPack {
    pub fn build(flight: &Flight) -> Result<(Self, ExportEvent), String> {
        let json = pack(flight)?;
        let output = Self {
            file_name: format!("flightmint-{}.json", flight.release_id),
            content_type: "application/json",
            json,
        };
        let event = ExportEvent::PackReady {
            bytes: output.json.len(),
        };
        Ok((output, event))
    }
    pub fn verify(&self) -> Result<(), String> {
        let value: serde_json::Value =
            serde_json::from_str(&self.json).map_err(|e| e.to_string())?;
        if value
            .get("receipt")
            .and_then(|v| v.as_str())
            .is_none_or(|v| v.len() != 64)
        {
            return Err("export receipt missing or malformed".into());
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn abstained_export_rejects() {
        let f = Flight {
            release_id: "r".into(),
            probes: vec![],
            minutes: 0,
            unexplained_share: 1.,
            verdict: Verdict::Abstain,
            reasons: vec![],
        };
        assert!(pack(&f).is_err())
    }
    #[test]
    fn ready_pack_verifies_receipt_shape() {
        let flight = Flight {
            release_id: "r".into(),
            probes: vec![probe_contract::Probe {
                id: "p".into(),
                capability: "c".into(),
                minutes: 2,
                expected_flip: 0.5,
                ancestry: "a".into(),
                source: "s".into(),
            }],
            minutes: 2,
            unexplained_share: 0.2,
            verdict: Verdict::ReadyToRehearse,
            reasons: vec![],
        };
        let (pack, _) = ExportPack::build(&flight).unwrap();
        assert!(pack.verify().is_ok());
    }
}
