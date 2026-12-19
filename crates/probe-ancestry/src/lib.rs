#![forbid(unsafe_code)]
use probe_contract::Probe;
use std::collections::BTreeMap;
pub fn discounts(probes: &[Probe]) -> BTreeMap<String, f64> {
    let mut counts = BTreeMap::new();
    for p in probes {
        *counts.entry(p.ancestry.clone()).or_insert(0usize) += 1;
    }
    counts
        .into_iter()
        .map(|(k, n)| (k, 1.0 / (n as f64).sqrt()))
        .collect()
}
pub fn independent_sources(probes: &[Probe]) -> usize {
    probes
        .iter()
        .map(|p| &p.ancestry)
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicates_discount() {
        let p = Probe {
            id: "1".into(),
            capability: "c".into(),
            minutes: 1,
            expected_flip: 1.,
            ancestry: "same".into(),
            source: "x".into(),
        };
        assert!(discounts(&[p.clone(), p])["same"] < 1.0);
    }
}
