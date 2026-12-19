#![forbid(unsafe_code)]
use probe_contract::{Flight, Verdict};
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub probe_id: String,
    pub failed: bool,
    pub confidence: f64,
}
pub fn rehearse(flight: &Flight, outcomes: &[Outcome]) -> Result<f64, &'static str> {
    if flight.verdict == Verdict::Abstain {
        return Err("abstained flight cannot rehearse");
    };
    if outcomes
        .iter()
        .any(|o| !flight.probes.iter().any(|p| p.id == o.probe_id))
    {
        return Err("outcome references probe outside flight");
    };
    let total = outcomes.len().max(1) as f64;
    Ok(outcomes
        .iter()
        .map(|o| {
            if o.failed {
                o.confidence.clamp(0., 1.)
            } else {
                0.
            }
        })
        .sum::<f64>()
        / total)
}

/// Aggregate root for the sandbox-rehearsal bounded context.
#[derive(Debug, Clone)]
pub struct Rehearsal {
    release: String,
    outcomes: std::collections::BTreeMap<String, Outcome>,
    closed: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub enum RehearsalEvent {
    FindingRecorded(String),
    Closed { finding_rate: f64 },
}
pub trait RehearsalPort {
    fn execute(&mut self, probe_id: &str) -> Result<Outcome, String>;
}
impl Rehearsal {
    pub fn begin(flight: &Flight) -> Result<Self, &'static str> {
        if flight.verdict == Verdict::Abstain {
            return Err("cannot begin abstained rehearsal");
        }
        Ok(Self {
            release: flight.release_id.clone(),
            outcomes: std::collections::BTreeMap::new(),
            closed: false,
        })
    }
    pub fn record(
        &mut self,
        flight: &Flight,
        outcome: Outcome,
    ) -> Result<RehearsalEvent, &'static str> {
        if self.closed {
            return Err("rehearsal is closed");
        }
        if self.release != flight.release_id
            || !flight.probes.iter().any(|p| p.id == outcome.probe_id)
        {
            return Err("outcome does not belong to rehearsal");
        }
        let id = outcome.probe_id.clone();
        self.outcomes.insert(id.clone(), outcome);
        Ok(RehearsalEvent::FindingRecorded(id))
    }
    pub fn close(&mut self, flight: &Flight) -> Result<RehearsalEvent, &'static str> {
        let values: Vec<_> = self.outcomes.values().cloned().collect();
        let rate = rehearse(flight, &values)?;
        self.closed = true;
        Ok(RehearsalEvent::Closed { finding_rate: rate })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use probe_contract::Flight;
    #[test]
    fn abstention_stays_closed() {
        let f = Flight {
            release_id: "r".into(),
            probes: vec![],
            minutes: 0,
            unexplained_share: 1.,
            verdict: Verdict::Abstain,
            reasons: vec![],
        };
        assert!(rehearse(&f, &[]).is_err())
    }
    #[test]
    fn foreign_outcome_is_rejected() {
        let flight = Flight {
            release_id: "r".into(),
            probes: vec![probe_contract::Probe {
                id: "inside".into(),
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
        let mut rehearsal = Rehearsal::begin(&flight).unwrap();
        let outcome = Outcome {
            probe_id: "outside".into(),
            failed: true,
            confidence: 1.0,
        };
        assert!(rehearsal.record(&flight, outcome).is_err());
    }
}
