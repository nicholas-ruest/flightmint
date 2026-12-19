#![forbid(unsafe_code)]
use probe_contract::{Capability, ReleasePacket};
pub fn changed(packet: &ReleasePacket) -> Vec<Capability> {
    let mut c: Vec<_> = packet
        .capabilities
        .iter()
        .filter(|c| c.changed)
        .cloned()
        .collect();
    c.sort_by(|a, b| {
        b.criticality
            .total_cmp(&a.criticality)
            .then_with(|| a.id.cmp(&b.id))
    });
    c
}
pub fn has_capability(packet: &ReleasePacket, id: &str) -> bool {
    packet.capabilities.iter().any(|c| c.id == id)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_sort() {
        let p = ReleasePacket {
            release_id: "r".into(),
            budget_minutes: 5,
            ship_threshold: 0.8,
            capabilities: vec![
                Capability {
                    id: "b".into(),
                    changed: true,
                    criticality: 1.,
                },
                Capability {
                    id: "a".into(),
                    changed: true,
                    criticality: 1.,
                },
            ],
            failures: vec![],
        };
        assert_eq!(changed(&p)[0].id, "a");
    }
}
