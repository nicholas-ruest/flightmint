#![forbid(unsafe_code)]
use probe_contract::Failure;
pub fn normalized_weight(f: &Failure) -> f64 {
    let seen = if f.observed { 1.0 } else { 0.55 };
    (f.severity.clamp(0.0, 1.0) * seen) / (f.minutes.max(1) as f64).sqrt()
}
pub fn observed_coverage(items: &[Failure]) -> f64 {
    if items.is_empty() {
        return 0.0;
    }
    items.iter().filter(|f| f.observed).count() as f64 / items.len() as f64
}

/// Aggregate root for the failure-memory bounded context.
#[derive(Debug, Default)]
pub struct FailureMemory {
    failures: Vec<Failure>,
    identities: std::collections::BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryEvent {
    FailureRemembered(String),
    DuplicateRejected(String),
}

pub trait HistoryPort {
    fn append(&mut self, failure: &Failure) -> Result<(), String>;
}

impl FailureMemory {
    pub fn remember(&mut self, failure: Failure) -> Result<HistoryEvent, HistoryEvent> {
        if !self.identities.insert(failure.id.clone()) {
            return Err(HistoryEvent::DuplicateRejected(failure.id));
        }
        let id = failure.id.clone();
        self.failures.push(failure);
        Ok(HistoryEvent::FailureRemembered(id))
    }
    pub fn failures(&self) -> &[Failure] {
        &self.failures
    }
    pub fn coverage(&self) -> f64 {
        observed_coverage(&self.failures)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observed_wins() {
        let mut f = Failure {
            id: "f".into(),
            capability: "c".into(),
            minutes: 9,
            severity: 0.9,
            ancestry: "a".into(),
            observed: false,
        };
        let x = normalized_weight(&f);
        f.observed = true;
        assert!(normalized_weight(&f) > x);
    }
    #[test]
    fn duplicate_identity_is_rejected_without_mutation() {
        let failure = Failure {
            id: "same".into(),
            capability: "tool".into(),
            minutes: 2,
            severity: 0.8,
            ancestry: "incident".into(),
            observed: true,
        };
        let mut memory = FailureMemory::default();
        assert!(memory.remember(failure.clone()).is_ok());
        assert!(memory.remember(failure).is_err());
        assert_eq!(memory.failures().len(), 1);
    }
}
