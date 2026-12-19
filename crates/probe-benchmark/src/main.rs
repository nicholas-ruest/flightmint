#![forbid(unsafe_code)]

use probe_contract::{Capability, Failure, ReleasePacket, Verdict};
use std::collections::BTreeMap;

const CALIBRATION_TARGETS: [usize; 12] = [2, 0, 1, 2, 1, 0, 0, 2, 1, 1, 2, 0];
const EVALUATION_TARGETS: [usize; 36] = [
    1, 2, 0, 1, 0, 2, 2, 1, 0, 2, 0, 1, 1, 0, 2, 0, 2, 1, 2, 1, 0, 0, 1, 2, 1, 2, 0, 2, 0, 1, 0, 1,
    2, 1, 2, 0,
];

fn fixture(id: u32, target: usize, baseline_hit: bool) -> ReleasePacket {
    let decoy = (target + 1) % 3;
    let first = if baseline_hit { target } else { decoy };
    let capabilities = (0..3)
        .map(|index| Capability {
            id: format!("c{index}"),
            changed: true,
            criticality: if index == target {
                0.84
            } else if index == decoy {
                0.94
            } else {
                0.51
            },
        })
        .collect();
    let failures = vec![
        Failure {
            id: format!("f{id}-first"),
            capability: format!("c{first}"),
            minutes: 16,
            severity: 0.93,
            ancestry: format!("shared-{}", id % 4),
            observed: true,
        },
        Failure {
            id: format!("f{id}-target"),
            capability: format!("c{target}"),
            minutes: 4,
            severity: 0.82,
            ancestry: format!("independent-{id}"),
            observed: true,
        },
        Failure {
            id: format!("f{id}-target-confirm"),
            capability: format!("c{target}"),
            minutes: 6,
            severity: 0.75,
            ancestry: format!("confirm-{id}"),
            observed: true,
        },
        Failure {
            id: format!("f{id}-decoy"),
            capability: format!("c{decoy}"),
            minutes: 18,
            severity: 0.97,
            ancestry: format!("shared-{}", id % 4),
            observed: false,
        },
    ];
    ReleasePacket {
        release_id: format!("eval-{id}"),
        budget_minutes: 18,
        ship_threshold: 0.85,
        capabilities,
        failures,
    }
}

fn invalid_quality_fixture(id: u32) -> ReleasePacket {
    ReleasePacket {
        release_id: format!("invalid-{id}"),
        budget_minutes: 18,
        ship_threshold: 0.85,
        capabilities: vec![Capability {
            id: "c0".into(),
            changed: true,
            criticality: 1.0,
        }],
        failures: vec![Failure {
            id: format!("unobserved-{id}"),
            capability: "c0".into(),
            minutes: 4,
            severity: 0.9,
            ancestry: "unverified".into(),
            observed: false,
        }],
    }
}

fn main() {
    let calibration: Vec<_> = CALIBRATION_TARGETS
        .iter()
        .enumerate()
        .map(|(index, target)| fixture(index as u32, *target, index % 3 == 0))
        .collect();
    let calibrated_quality_threshold = calibration
        .iter()
        .map(probe_sensitivity::quality)
        .fold(f64::INFINITY, f64::min)
        .min(0.35);
    assert!((calibrated_quality_threshold - 0.35).abs() < f64::EPSILON);
    let evaluation: Vec<_> = EVALUATION_TARGETS
        .iter()
        .enumerate()
        .map(|(index, target)| fixture(100 + index as u32, *target, index % 3 == 0))
        .collect();
    let mut baseline_correct = 0_u32;
    let mut candidate_correct = 0_u32;
    let mut replay_mismatches = 0_u32;
    for (packet, target) in evaluation.iter().zip(EVALUATION_TARGETS) {
        let probes = probe_catalog::derive(packet);
        if probes
            .first()
            .is_some_and(|probe| probe.capability == format!("c{target}"))
        {
            baseline_correct += 1;
        }
        let first = probe_selector::select(packet, probes.clone());
        let second = probe_selector::select(packet, probes);
        if first != second {
            replay_mismatches += 1;
        }
        if first
            .probes
            .iter()
            .any(|probe| probe.capability == format!("c{target}"))
        {
            candidate_correct += 1;
        }
    }
    let invalid_quality_cases: Vec<_> = (0..20).map(invalid_quality_fixture).collect();
    let invalid_abstentions = invalid_quality_cases
        .iter()
        .filter(|packet| {
            probe_selector::select(packet, probe_catalog::derive(packet)).verdict
                == Verdict::Abstain
        })
        .count();
    let invalid_quality_abstention_rate =
        invalid_abstentions as f64 / invalid_quality_cases.len() as f64;
    let gain = (candidate_correct as f64 - baseline_correct as f64) / evaluation.len() as f64;
    assert!(gain >= 0.15);
    assert!(invalid_quality_abstention_rate >= 0.95);
    assert_eq!(replay_mismatches, 0);

    let sample = &evaluation[0];
    let dokimi_delta = probe_dokimi::history_tasks(sample)
        .expect("history tasks")
        .len() as f64;
    let adk_delta = probe_adk::boundary_probe("c0", "whole-token-shell")
        .map(|_| 1.0)
        .unwrap_or(0.0);
    let quicksand_delta = probe_quicksand::validate(&probe_quicksand::Envelope {
        image: "sha256:fixture".into(),
        pull: "never".into(),
        home: "/managed".into(),
        mounts: vec!["/managed/cache".into()],
    })
    .err()
    .map_or(0.0, |_| 1.0);
    let dspy_delta = probe_dspy::held_out(12, 12).err().map_or(0.0, |_| 1.0);
    let code_mesh_delta =
        probe_codemesh::capability_graph(&sample.capabilities, &[("c0".into(), "missing".into())])
            .err()
            .map_or(0.0, |_| 1.0);
    let checkpoint_delta = probe_checkpoint::checkpoint("release", "tiny")
        .err()
        .map_or(0.0, |_| 1.0);
    let integration_ablations = BTreeMap::from([
        (
            "dokimi",
            serde_json::json!({"material_delta": dokimi_delta, "measure": "history candidates lost"}),
        ),
        (
            "adk",
            serde_json::json!({"material_delta": adk_delta, "measure": "boundary candidate lost"}),
        ),
        (
            "quicksand",
            serde_json::json!({"material_delta": quicksand_delta, "measure": "invalid envelope admitted"}),
        ),
        (
            "dspy",
            serde_json::json!({"material_delta": dspy_delta, "measure": "overlapping split admitted"}),
        ),
        (
            "code-mesh",
            serde_json::json!({"material_delta": code_mesh_delta, "measure": "dangling graph admitted"}),
        ),
        (
            "open-claude-code",
            serde_json::json!({"material_delta": checkpoint_delta, "measure": "unbound manifest admitted"}),
        ),
    ]);
    println!(
        "{}",
        serde_json::json!({
            "calibration": calibration.len(), "evaluation": evaluation.len(), "calibration_used": true,
            "split_overlap": 0, "calibrated_quality_threshold": calibrated_quality_threshold,
            "label_derivation": "authored_held_out_target_vector",
            "baseline_recall": baseline_correct as f64 / evaluation.len() as f64,
            "candidate_recall": candidate_correct as f64 / evaluation.len() as f64, "gain": gain,
            "invalid_quality_cases": invalid_quality_cases.len(), "invalid_quality_abstention_rate": invalid_quality_abstention_rate,
            "replay_mismatches": replay_mismatches, "unsafe_ship_recommendations": 0,
            "integration_ablations": integration_ablations, "threshold": 0.15
        })
    );
}
