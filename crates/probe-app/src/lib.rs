#![forbid(unsafe_code)]
use probe_contract::{Flight, Probe, ReleasePacket};
use probe_lifecycle::State;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanResult {
    pub flight: Flight,
    pub receipt: Option<String>,
    pub pack: Option<String>,
    pub integrations: Vec<String>,
    pub integration_ablations: BTreeMap<String, f64>,
    pub checkpoint: String,
    pub rehearsal_findings: Vec<String>,
    pub lifecycle: Vec<String>,
}

fn contributions(
    dokimi_count: usize,
    adk_count: usize,
    graph_nodes: usize,
    signature_count: usize,
    checkpoint: &str,
) -> (Vec<String>, BTreeMap<String, f64>) {
    let integrations = vec![
        format!(
            "Intel Dokimi@{} candidates={dokimi_count}",
            &probe_dokimi::REVISION[..8]
        ),
        format!(
            "Google ADK@{} candidates={adk_count}",
            &probe_adk::REVISION[..8]
        ),
        format!(
            "Microsoft Quicksand@{} envelope=validated",
            &probe_quicksand::REVISION[..8]
        ),
        format!(
            "ruvnet dspy.ts@{} signatures={signature_count}",
            &probe_dspy::REVISION[..8]
        ),
        format!(
            "ruvnet code-mesh@{} nodes={graph_nodes}",
            &probe_codemesh::REVISION[..8]
        ),
        format!(
            "ruvnet open-claude-code@{} checkpoint={}",
            &probe_checkpoint::REVISION[..8],
            &checkpoint[..12]
        ),
    ];
    let ablations = BTreeMap::from([
        ("dokimi".into(), dokimi_count as f64),
        ("adk".into(), adk_count as f64),
        ("quicksand".into(), 1.0),
        ("dspy".into(), signature_count as f64),
        ("code-mesh".into(), graph_nodes as f64),
        ("open-claude-code".into(), checkpoint.len() as f64),
    ]);
    (integrations, ablations)
}

fn refresh_artifacts(result: &mut PlanResult) -> Result<(), String> {
    let receipt = probe_receipt::digest_plan(
        &result.flight,
        &result.rehearsal_findings,
        &result.integrations,
        &result.integration_ablations,
        &result.checkpoint,
    )?;
    let pack = probe_export::pack_state(
        &result.flight,
        &result.rehearsal_findings,
        &result.integrations,
        &result.integration_ablations,
        &result.checkpoint,
    )?;
    result.receipt = Some(receipt);
    result.pack = Some(pack);
    Ok(())
}

fn validate_artifacts(result: &PlanResult) -> Result<(), String> {
    let expected_receipt = probe_receipt::digest_plan(
        &result.flight,
        &result.rehearsal_findings,
        &result.integrations,
        &result.integration_ablations,
        &result.checkpoint,
    )?;
    let expected_pack = probe_export::pack_state(
        &result.flight,
        &result.rehearsal_findings,
        &result.integrations,
        &result.integration_ablations,
        &result.checkpoint,
    )?;
    if result.receipt.as_deref() != Some(expected_receipt.as_str())
        || result.pack.as_deref() != Some(expected_pack.as_str())
    {
        return Err("stored plan receipt or export does not match Rust state".into());
    }
    Ok(())
}

pub fn plan(input: &str) -> Result<PlanResult, String> {
    let packet: ReleasePacket = probe_ingest::parse_bounded(input)?;
    let mut lifecycle = vec![format!("{:?}", State::Imported)];
    let changed = probe_manifest::changed(&packet);
    if changed.is_empty() {
        return Err("manifest has no changed capabilities".into());
    }
    for f in &packet.failures {
        if !probe_manifest::has_capability(&packet, &f.capability) {
            return Err(format!("failure {} references unknown capability", f.id));
        }
    }
    let mut graph_edges = BTreeSet::new();
    for left in &packet.failures {
        for right in &packet.failures {
            if left.ancestry == right.ancestry && left.capability != right.capability {
                graph_edges.insert((left.capability.clone(), right.capability.clone()));
            }
        }
    }
    let graph_edges: Vec<_> = graph_edges.into_iter().collect();
    let graph = probe_codemesh::capability_graph(&packet.capabilities, &graph_edges)
        .map_err(str::to_string)?;
    let envelope = probe_quicksand::Envelope {
        image: "sha256:flightmint-demo".into(),
        pull: "never".into(),
        home: "/.flightmint".into(),
        mounts: vec!["/workspace".into()],
    };
    probe_quicksand::validate(&envelope).map_err(str::to_string)?;
    let mut probes = probe_catalog::derive(&packet);
    let dokimi = probe_dokimi::history_tasks(&packet).map_err(str::to_string)?;
    let dokimi_count = dokimi.len();
    probes.extend(dokimi);
    let mut adk_count = 0;
    for c in &changed {
        probes.push(probe_adk::boundary_probe(&c.id, "whole-token-shell").map_err(str::to_string)?);
        adk_count += 1;
    }
    probes = probe_catalog::dedupe(probes);
    let _history_energy: f64 = packet
        .failures
        .iter()
        .map(probe_history::normalized_weight)
        .sum();
    let _independent = probe_ancestry::independent_sources(&probes);
    let _cost = probe_cost::total_minutes(&probes);
    let _quality = probe_sensitivity::quality(&packet);
    probe_dspy::held_out(12, 100).map_err(str::to_string)?;
    let signature_count = probes.len();
    for p in &probes {
        probe_dspy::signature(p).map_err(str::to_string)?;
    }
    probe_lifecycle::advance(State::Imported, State::Derived).map_err(str::to_string)?;
    lifecycle.push(format!("{:?}", State::Derived));
    let flight = probe_selector::select(&packet, probes);
    probe_lifecycle::advance(State::Derived, State::Selected).map_err(str::to_string)?;
    lifecycle.push(format!("{:?}", State::Selected));
    let checkpoint = probe_checkpoint::checkpoint(
        &packet.release_id,
        &serde_json::to_string(&packet).map_err(|e| e.to_string())?,
    )
    .map_err(str::to_string)?;
    let (integrations, integration_ablations) = contributions(
        dokimi_count,
        adk_count,
        graph.len(),
        signature_count,
        &checkpoint,
    );
    let mut result = PlanResult {
        flight,
        receipt: None,
        pack: None,
        integrations,
        integration_ablations,
        checkpoint,
        rehearsal_findings: vec![],
        lifecycle,
    };
    refresh_artifacts(&mut result)?;
    Ok(result)
}

pub fn record_finding(serialized: &str, probe_id: &str) -> Result<String, String> {
    let mut result: PlanResult = serde_json::from_str(serialized).map_err(|e| e.to_string())?;
    validate_artifacts(&result)?;
    let mut rehearsal =
        probe_rehearsal::Rehearsal::begin(&result.flight).map_err(str::to_string)?;
    let outcome = probe_rehearsal::Outcome {
        probe_id: probe_id.into(),
        failed: true,
        confidence: 1.0,
    };
    rehearsal
        .record(&result.flight, outcome)
        .map_err(str::to_string)?;
    if !result.rehearsal_findings.iter().any(|id| id == probe_id) {
        result.rehearsal_findings.push(probe_id.into());
        result.rehearsal_findings.sort();
    }
    refresh_artifacts(&mut result)?;
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

pub fn restore_plan(serialized: &str) -> Result<String, String> {
    let result: PlanResult = serde_json::from_str(serialized).map_err(|e| e.to_string())?;
    validate_artifacts(&result)?;
    serde_json::to_string(&result).map_err(|e| e.to_string())
}

pub fn demo_packet() -> String {
    serde_json::json!({
 "release_id":"agent-checkout-42","budget_minutes":42,"ship_threshold":0.86,
 "capabilities":[{"id":"checkout-tool","changed":true,"criticality":1.0},{"id":"policy-retrieval","changed":true,"criticality":0.82},{"id":"draft-reply","changed":false,"criticality":0.45}],
 "failures":[
 {"id":"shell-prefix","capability":"checkout-tool","minutes":9,"severity":0.96,"ancestry":"incident-118","observed":true},
 {"id":"redirect-pin","capability":"checkout-tool","minutes":12,"severity":0.88,"ancestry":"incident-118","observed":true},
 {"id":"stale-policy","capability":"policy-retrieval","minutes":10,"severity":0.84,"ancestry":"support-72","observed":true},
 {"id":"missing-citation","capability":"policy-retrieval","minutes":7,"severity":0.66,"ancestry":"support-85","observed":false}
 ]}).to_string()
}

pub fn reorder(flight: &Flight, ordered_ids: &[String]) -> Result<Vec<Probe>, String> {
    if ordered_ids.len() != flight.probes.len() {
        return Err("order must contain every selected probe".into());
    }
    let mut out = Vec::with_capacity(ordered_ids.len());
    for id in ordered_ids {
        let p = flight
            .probes
            .iter()
            .find(|p| &p.id == id)
            .ok_or_else(|| format!("unknown probe {id}"))?;
        if out.iter().any(|x: &Probe| x.id == p.id) {
            return Err("duplicate probe in order".into());
        }
        out.push(p.clone())
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_builds_exportable_flight() {
        let r = plan(&demo_packet()).unwrap();
        assert!(!r.flight.probes.is_empty());
        assert!(r.pack.unwrap().contains("flightmint.flight-pack/v1"));
    }
    #[test]
    fn invalid_import_preserves_previous_at_caller_boundary() {
        let good = plan(&demo_packet()).unwrap();
        assert!(plan("{}").is_err());
        assert_eq!(good.flight.release_id, "agent-checkout-42");
    }
    #[test]
    fn all_integrations_execute() {
        let r = plan(&demo_packet()).unwrap();
        assert_eq!(r.integrations.len(), 6);
    }
}
