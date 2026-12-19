#![forbid(unsafe_code)]
use probe_contract::{Probe, ReleasePacket};
pub fn derive(packet: &ReleasePacket) -> Vec<Probe> {
    packet
        .failures
        .iter()
        .map(|f| Probe {
            id: format!("history:{}", f.id),
            capability: f.capability.clone(),
            minutes: f.minutes.max(1),
            expected_flip: f.severity.clamp(0.0, 1.0),
            ancestry: f.ancestry.clone(),
            source: "history".into(),
        })
        .collect()
}
pub fn dedupe(mut probes: Vec<Probe>) -> Vec<Probe> {
    probes.sort_by(|a, b| a.id.cmp(&b.id));
    probes.dedup_by(|a, b| a.id == b.id);
    probes
}

/// Aggregate root for the probe-catalog bounded context.
#[derive(Debug, Default)]
pub struct ProbeCatalog {
    probes: std::collections::BTreeMap<String, Probe>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogEvent {
    ProbeRegistered(String),
    ConflictingProbe(String),
}
pub trait CatalogPort {
    fn publish(&mut self, probes: &[Probe]) -> Result<(), String>;
}
impl ProbeCatalog {
    pub fn register(&mut self, probe: Probe) -> Result<CatalogEvent, CatalogEvent> {
        if let Some(existing) = self.probes.get(&probe.id) {
            if existing == &probe {
                return Ok(CatalogEvent::ProbeRegistered(probe.id));
            }
            return Err(CatalogEvent::ConflictingProbe(probe.id));
        }
        let id = probe.id.clone();
        self.probes.insert(id.clone(), probe);
        Ok(CatalogEvent::ProbeRegistered(id))
    }
    pub fn ordered(&self) -> Vec<Probe> {
        self.probes.values().cloned().collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedupes_identity() {
        let p = Probe {
            id: "x".into(),
            capability: "c".into(),
            minutes: 1,
            expected_flip: 0.2,
            ancestry: "a".into(),
            source: "h".into(),
        };
        assert_eq!(dedupe(vec![p.clone(), p]).len(), 1);
    }
    #[test]
    fn conflicting_probe_identity_is_not_overwritten() {
        let mut catalog = ProbeCatalog::default();
        let a = Probe {
            id: "p".into(),
            capability: "one".into(),
            minutes: 2,
            expected_flip: 0.5,
            ancestry: "a".into(),
            source: "history".into(),
        };
        let mut b = a.clone();
        b.capability = "two".into();
        catalog.register(a).unwrap();
        assert!(catalog.register(b).is_err());
        assert_eq!(catalog.ordered()[0].capability, "one");
    }
}
