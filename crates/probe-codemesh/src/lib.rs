#![forbid(unsafe_code)]
use probe_contract::Capability;
use std::collections::{BTreeMap, BTreeSet};
pub const REVISION: &str = "453d179a2f886ec49467a83a46124409c0e92d0c";
pub fn capability_graph(
    items: &[Capability],
    edges: &[(String, String)],
) -> Result<BTreeMap<String, BTreeSet<String>>, &'static str> {
    let ids: BTreeSet<_> = items.iter().map(|c| c.id.clone()).collect();
    let mut out: BTreeMap<String, BTreeSet<String>> =
        ids.iter().map(|i| (i.clone(), BTreeSet::new())).collect();
    for (a, b) in edges {
        if !ids.contains(a) || !ids.contains(b) {
            return Err("dangling capability edge");
        };
        out.get_mut(a).expect("known source").insert(b.clone());
    }
    Ok(out)
}

/// Aggregate root for the capability-graph bounded context.
#[derive(Debug)]
pub struct CapabilityMap {
    nodes: BTreeMap<String, BTreeSet<String>>,
    epoch: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphEvent {
    Rebuilt {
        nodes: usize,
        edges: usize,
        epoch: u64,
    },
}
pub trait GraphPort {
    fn persist(
        &mut self,
        epoch: u64,
        nodes: &BTreeMap<String, BTreeSet<String>>,
    ) -> Result<(), String>;
}
impl CapabilityMap {
    pub fn rebuild(
        items: &[Capability],
        edges: &[(String, String)],
        epoch: u64,
    ) -> Result<(Self, GraphEvent), &'static str> {
        if epoch == 0 {
            return Err("graph epoch must be positive");
        }
        let nodes = capability_graph(items, edges)?;
        let edge_count = nodes.values().map(BTreeSet::len).sum();
        let event = GraphEvent::Rebuilt {
            nodes: nodes.len(),
            edges: edge_count,
            epoch,
        };
        Ok((Self { nodes, epoch }, event))
    }
    pub fn descendants(&self, id: &str) -> Option<&BTreeSet<String>> {
        self.nodes.get(id)
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dangling_rejects() {
        let c = Capability {
            id: "a".into(),
            changed: true,
            criticality: 1.,
        };
        assert!(capability_graph(&[c], &[("a".into(), "b".into())]).is_err())
    }
    #[test]
    fn zero_epoch_is_rejected() {
        let capability = Capability {
            id: "a".into(),
            changed: true,
            criticality: 1.0,
        };
        assert!(CapabilityMap::rebuild(&[capability], &[], 0).is_err());
    }
}
