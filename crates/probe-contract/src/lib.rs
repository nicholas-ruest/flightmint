#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ReleasePacket {
    pub release_id: String,
    pub budget_minutes: u32,
    pub ship_threshold: f64,
    pub capabilities: Vec<Capability>,
    pub failures: Vec<Failure>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    pub id: String,
    pub changed: bool,
    pub criticality: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Failure {
    pub id: String,
    pub capability: String,
    pub minutes: u32,
    pub severity: f64,
    pub ancestry: String,
    pub observed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Probe {
    pub id: String,
    pub capability: String,
    pub minutes: u32,
    pub expected_flip: f64,
    pub ancestry: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Flight {
    pub release_id: String,
    pub probes: Vec<Probe>,
    pub minutes: u32,
    pub unexplained_share: f64,
    pub verdict: Verdict,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Verdict {
    ReadyToRehearse,
    Abstain,
}

#[derive(Debug, Error, PartialEq)]
pub enum ContractError {
    #[error("release id is required")]
    MissingRelease,
    #[error("budget must be within 5..=480 minutes")]
    InvalidBudget,
    #[error("ship threshold must be within 0.5..=0.99")]
    InvalidThreshold,
    #[error("at least one capability is required")]
    EmptyCapabilities,
}

impl ReleasePacket {
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.release_id.trim().is_empty() {
            return Err(ContractError::MissingRelease);
        }
        if !(5..=480).contains(&self.budget_minutes) {
            return Err(ContractError::InvalidBudget);
        }
        if !(0.5..=0.99).contains(&self.ship_threshold) {
            return Err(ContractError::InvalidThreshold);
        }
        if self.capabilities.is_empty() {
            return Err(ContractError::EmptyCapabilities);
        }
        Ok(())
    }
}

/// Aggregate root for the release-intake bounded context.
#[derive(Debug, Clone)]
pub struct ReleaseIntake {
    packet: ReleasePacket,
    revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntakeEvent {
    Accepted { release_id: String, revision: u64 },
    BudgetChanged { from: u32, to: u32, revision: u64 },
}

pub trait IntakeRepository {
    fn store(&mut self, aggregate: &ReleaseIntake) -> Result<(), String>;
}

impl ReleaseIntake {
    pub fn accept(packet: ReleasePacket) -> Result<(Self, IntakeEvent), ContractError> {
        packet.validate()?;
        let event = IntakeEvent::Accepted {
            release_id: packet.release_id.clone(),
            revision: 1,
        };
        Ok((
            Self {
                packet,
                revision: 1,
            },
            event,
        ))
    }
    pub fn change_budget(&mut self, to: u32) -> Result<IntakeEvent, ContractError> {
        if !(5..=480).contains(&to) {
            return Err(ContractError::InvalidBudget);
        }
        let from = self.packet.budget_minutes;
        self.packet.budget_minutes = to;
        self.revision += 1;
        Ok(IntakeEvent::BudgetChanged {
            from,
            to,
            revision: self.revision,
        })
    }
    pub fn packet(&self) -> &ReleasePacket {
        &self.packet
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget_fails_closed() {
        let p = ReleasePacket {
            release_id: "r".into(),
            budget_minutes: 0,
            ship_threshold: 0.8,
            capabilities: vec![Capability {
                id: "c".into(),
                changed: true,
                criticality: 1.,
            }],
            failures: vec![],
        };
        assert_eq!(p.validate(), Err(ContractError::InvalidBudget));
    }
    #[test]
    fn aggregate_rejects_invalid_budget_transition() {
        let packet = ReleasePacket {
            release_id: "release".into(),
            budget_minutes: 30,
            ship_threshold: 0.8,
            capabilities: vec![Capability {
                id: "tool".into(),
                changed: true,
                criticality: 0.9,
            }],
            failures: vec![],
        };
        let (mut intake, _) = ReleaseIntake::accept(packet).unwrap();
        assert_eq!(intake.change_budget(2), Err(ContractError::InvalidBudget));
        assert_eq!(intake.packet().budget_minutes, 30);
    }
}
