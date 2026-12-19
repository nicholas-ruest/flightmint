#![forbid(unsafe_code)]
use probe_contract::{Probe, ReleasePacket};
use probe_history::observed_coverage;
pub fn quality(packet: &ReleasePacket) -> f64 {
    let coverage = observed_coverage(&packet.failures);
    let changed = packet.capabilities.iter().filter(|c| c.changed).count();
    if changed == 0 {
        0.0
    } else {
        (coverage * 0.7 + (packet.failures.len().min(8) as f64 / 8.0) * 0.3).clamp(0.0, 1.0)
    }
}
pub fn decision_value(p: &Probe, criticality: f64, discount: f64) -> f64 {
    p.expected_flip.clamp(0., 1.) * criticality.clamp(0., 1.) * discount / p.minutes.max(1) as f64
}
pub fn unexplained_share(packet: &ReleasePacket) -> f64 {
    (1.0 - quality(packet)).clamp(0., 1.)
}

/// Aggregate root for the decision-sensitivity bounded context.
#[derive(Debug, Clone)]
pub struct SensitivityMap {
    quality: f64,
    unexplained: f64,
    values: std::collections::BTreeMap<String, f64>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum SensitivityEvent {
    Attributed { probes: usize, unexplained: f64 },
    Abstained { quality: f64 },
}
pub trait SensitivityPort {
    fn record(&mut self, map: &SensitivityMap) -> Result<(), String>;
}
impl SensitivityMap {
    pub fn attribute(
        packet: &ReleasePacket,
        probes: &[Probe],
    ) -> Result<(Self, SensitivityEvent), SensitivityEvent> {
        let q = quality(packet);
        if q < 0.35 {
            return Err(SensitivityEvent::Abstained { quality: q });
        }
        let values = probes
            .iter()
            .map(|p| {
                let c = packet
                    .capabilities
                    .iter()
                    .find(|c| c.id == p.capability)
                    .map_or(0.2, |c| c.criticality);
                (p.id.clone(), decision_value(p, c, 1.0))
            })
            .collect();
        let unexplained = unexplained_share(packet);
        Ok((
            Self {
                quality: q,
                unexplained,
                values,
            },
            SensitivityEvent::Attributed {
                probes: probes.len(),
                unexplained,
            },
        ))
    }
    pub fn value(&self, id: &str) -> Option<f64> {
        self.values.get(id).copied()
    }
    pub fn quality(&self) -> f64 {
        self.quality
    }
    pub fn unexplained(&self) -> f64 {
        self.unexplained
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_changes_abstains() {
        let p = ReleasePacket {
            release_id: "r".into(),
            budget_minutes: 10,
            ship_threshold: 0.8,
            capabilities: vec![],
            failures: vec![],
        };
        assert_eq!(quality(&p), 0.0);
    }
    #[test]
    fn low_quality_map_abstains_instead_of_fabricating_values() {
        let packet = ReleasePacket {
            release_id: "r".into(),
            budget_minutes: 10,
            ship_threshold: 0.8,
            capabilities: vec![probe_contract::Capability {
                id: "c".into(),
                changed: true,
                criticality: 1.0,
            }],
            failures: vec![],
        };
        assert!(matches!(
            SensitivityMap::attribute(&packet, &[]),
            Err(SensitivityEvent::Abstained { .. })
        ));
    }
}
