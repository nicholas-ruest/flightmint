#![forbid(unsafe_code)]
use probe_contract::Probe;
pub fn total_minutes(probes: &[Probe]) -> u32 {
    probes.iter().map(|p| p.minutes).sum()
}
pub fn within_budget(probes: &[Probe], budget: u32) -> bool {
    total_minutes(probes) <= budget
}
pub fn efficiency(p: &Probe) -> f64 {
    p.expected_flip / p.minutes.max(1) as f64
}

/// Aggregate root for the evidence-economics bounded context.
#[derive(Debug, Clone)]
pub struct FlightBudget {
    limit: u32,
    reserved: u32,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BudgetEvent {
    Reserved {
        probe: String,
        minutes: u32,
        remaining: u32,
    },
}
pub trait CostPort {
    fn quote(&self, probe: &Probe) -> Result<u32, String>;
}
impl FlightBudget {
    pub fn new(limit: u32) -> Result<Self, &'static str> {
        if limit < 5 {
            Err("flight budget below minimum")
        } else {
            Ok(Self { limit, reserved: 0 })
        }
    }
    pub fn reserve(&mut self, probe: &Probe) -> Result<BudgetEvent, &'static str> {
        if self.reserved.saturating_add(probe.minutes) > self.limit {
            return Err("probe exceeds remaining budget");
        }
        self.reserved += probe.minutes;
        Ok(BudgetEvent::Reserved {
            probe: probe.id.clone(),
            minutes: probe.minutes,
            remaining: self.limit - self.reserved,
        })
    }
    pub fn remaining(&self) -> u32 {
        self.limit - self.reserved
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn includes_every_probe() {
        let p = Probe {
            id: "x".into(),
            capability: "c".into(),
            minutes: 7,
            expected_flip: 0.2,
            ancestry: "a".into(),
            source: "s".into(),
        };
        assert_eq!(total_minutes(&[p.clone(), p]), 14);
    }
    #[test]
    fn failed_reservation_preserves_remaining_budget() {
        let mut budget = FlightBudget::new(5).unwrap();
        let probe = Probe {
            id: "slow".into(),
            capability: "c".into(),
            minutes: 6,
            expected_flip: 1.0,
            ancestry: "a".into(),
            source: "s".into(),
        };
        assert!(budget.reserve(&probe).is_err());
        assert_eq!(budget.remaining(), 5);
    }
}
