#![forbid(unsafe_code)]
use probe_ancestry::discounts;
use probe_contract::{Flight, Probe, ReleasePacket, Verdict};
use probe_cost::total_minutes;
use probe_sensitivity::{decision_value, quality, unexplained_share};
pub fn select(packet: &ReleasePacket, mut probes: Vec<Probe>) -> Flight {
    let q = quality(packet);
    if q < 0.35 {
        return Flight {
            release_id: packet.release_id.clone(),
            probes: vec![],
            minutes: 0,
            unexplained_share: unexplained_share(packet),
            verdict: Verdict::Abstain,
            reasons: vec!["evidence quality below 0.35".into()],
        };
    }
    let ds = discounts(&probes);
    probes.sort_by(|a, b| {
        let ca = packet
            .capabilities
            .iter()
            .find(|c| c.id == a.capability)
            .map_or(0.2, |c| c.criticality);
        let cb = packet
            .capabilities
            .iter()
            .find(|c| c.id == b.capability)
            .map_or(0.2, |c| c.criticality);
        decision_value(b, cb, ds[&b.ancestry])
            .total_cmp(&decision_value(a, ca, ds[&a.ancestry]))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut chosen = Vec::new();
    let mut spent = 0;
    for p in probes {
        if spent + p.minutes <= packet.budget_minutes {
            spent += p.minutes;
            chosen.push(p)
        }
    }
    let verdict = if chosen.is_empty() {
        Verdict::Abstain
    } else {
        Verdict::ReadyToRehearse
    };
    Flight {
        release_id: packet.release_id.clone(),
        minutes: total_minutes(&chosen),
        probes: chosen,
        unexplained_share: unexplained_share(packet),
        verdict,
        reasons: vec![
            format!("quality={q:0.3}"),
            format!("budget={}m", packet.budget_minutes),
        ],
    }
}

/// Aggregate root for the test-flight bounded context.
#[derive(Debug, Clone)]
pub struct TestFlight {
    flight: Flight,
    revision: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlightEvent {
    Minted {
        release: String,
        probes: usize,
        revision: u64,
    },
    Reordered {
        revision: u64,
    },
}
pub trait FlightRepository {
    fn save(&mut self, flight: &TestFlight) -> Result<(), String>;
}
impl TestFlight {
    pub fn mint(
        packet: &ReleasePacket,
        probes: Vec<Probe>,
    ) -> Result<(Self, FlightEvent), &'static str> {
        let flight = select(packet, probes);
        if flight.verdict == Verdict::Abstain {
            return Err("abstained selection cannot mint a flight");
        }
        let event = FlightEvent::Minted {
            release: flight.release_id.clone(),
            probes: flight.probes.len(),
            revision: 1,
        };
        Ok((
            Self {
                flight,
                revision: 1,
            },
            event,
        ))
    }
    pub fn reorder(&mut self, ids: &[String]) -> Result<FlightEvent, &'static str> {
        if ids.len() != self.flight.probes.len() {
            return Err("order must include every probe");
        }
        let mut ordered = Vec::new();
        for id in ids {
            let p = self
                .flight
                .probes
                .iter()
                .find(|p| &p.id == id)
                .ok_or("unknown probe in order")?;
            if ordered.iter().any(|x: &Probe| x.id == p.id) {
                return Err("duplicate probe in order");
            }
            ordered.push(p.clone());
        }
        self.flight.probes = ordered;
        self.revision += 1;
        Ok(FlightEvent::Reordered {
            revision: self.revision,
        })
    }
    pub fn flight(&self) -> &Flight {
        &self.flight
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use probe_contract::{Capability, Failure};
    #[test]
    fn never_spends_over_budget() {
        let p = ReleasePacket {
            release_id: "r".into(),
            budget_minutes: 5,
            ship_threshold: 0.8,
            capabilities: vec![Capability {
                id: "c".into(),
                changed: true,
                criticality: 1.,
            }],
            failures: vec![Failure {
                id: "f".into(),
                capability: "c".into(),
                minutes: 6,
                severity: 1.,
                ancestry: "a".into(),
                observed: true,
            }],
        };
        let x = Probe {
            id: "p".into(),
            capability: "c".into(),
            minutes: 6,
            expected_flip: 1.,
            ancestry: "a".into(),
            source: "h".into(),
        };
        assert_eq!(select(&p, vec![x]).minutes, 0);
    }
    #[test]
    fn forged_reorder_preserves_original_flight() {
        let packet = ReleasePacket {
            release_id: "r".into(),
            budget_minutes: 8,
            ship_threshold: 0.8,
            capabilities: vec![Capability {
                id: "c".into(),
                changed: true,
                criticality: 1.0,
            }],
            failures: vec![Failure {
                id: "f".into(),
                capability: "c".into(),
                minutes: 4,
                severity: 1.0,
                ancestry: "a".into(),
                observed: true,
            }],
        };
        let probe = Probe {
            id: "p".into(),
            capability: "c".into(),
            minutes: 4,
            expected_flip: 1.0,
            ancestry: "a".into(),
            source: "h".into(),
        };
        let (mut flight, _) = TestFlight::mint(&packet, vec![probe]).unwrap();
        assert!(flight.reorder(&["forged".into()]).is_err());
        assert_eq!(flight.flight().probes[0].id, "p");
    }
}
