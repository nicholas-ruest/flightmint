#![forbid(unsafe_code)]
use probe_contract::Probe;
pub const REVISION: &str = "497032f8c743fec477e190ee4bd75fdd5c8c3196";
pub fn boundary_probe(capability: &str, kind: &str) -> Result<Probe, &'static str> {
    let supported = [
        "ssrf-redirect",
        "whole-token-shell",
        "private-tool",
        "yaml-constructor",
        "protected-write",
    ];
    if !supported.contains(&kind) {
        return Err("unknown ADK 1.40 boundary family");
    };
    Ok(Probe {
        id: format!("adk:{kind}"),
        capability: capability.into(),
        minutes: 7,
        expected_flip: 0.72,
        ancestry: format!("adk:{kind}"),
        source: format!("adk-python@{}", &REVISION[..8]),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_family_rejects() {
        assert!(boundary_probe("tool", "made-up").is_err())
    }
}
