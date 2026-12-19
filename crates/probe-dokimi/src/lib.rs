#![forbid(unsafe_code)]
use probe_contract::{Probe, ReleasePacket};
pub const REVISION: &str = "5f1fdf2cba1836b456b1ed8bb61715676d052cec";
pub fn history_tasks(packet: &ReleasePacket) -> Result<Vec<Probe>, &'static str> {
    if packet.failures.is_empty() {
        return Err("Dokimi history adapter requires failures");
    };
    Ok(packet
        .failures
        .iter()
        .map(|f| Probe {
            id: format!("dokimi:{}", f.id),
            capability: f.capability.clone(),
            minutes: f.minutes.max(2),
            expected_flip: f.severity,
            ancestry: f.ancestry.clone(),
            source: format!("dokimi@{}", &REVISION[..8]),
        })
        .collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    use probe_contract::{Capability, ReleasePacket};
    #[test]
    fn empty_history_rejects() {
        let p = ReleasePacket {
            release_id: "r".into(),
            budget_minutes: 5,
            ship_threshold: 0.8,
            capabilities: vec![Capability {
                id: "c".into(),
                changed: true,
                criticality: 1.,
            }],
            failures: vec![],
        };
        assert!(history_tasks(&p).is_err())
    }
}
