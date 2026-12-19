use std::process::Command;

fn run_benchmark() -> serde_json::Value {
    let output = Command::new(env!("CARGO_BIN_EXE_probe-benchmark"))
        .output()
        .expect("benchmark binary starts");
    assert!(output.status.success(), "benchmark process must pass");
    serde_json::from_slice(&output.stdout).expect("benchmark emits JSON")
}

#[test]
fn benchmark_uses_calibration_and_disjoint_held_out_evidence() {
    let report = run_benchmark();
    assert_eq!(report["calibration"], 12);
    assert_eq!(report["evaluation"], 36);
    assert_eq!(report["calibration_used"], true);
    assert_eq!(report["split_overlap"], 0);
    assert!(report["calibrated_quality_threshold"].as_f64().is_some());
    assert_ne!(
        report["label_derivation"], "seed_modulo_criticality",
        "labels cannot be recoverable from the same seed formula used to generate features"
    );
}

#[test]
fn benchmark_abstains_on_invalid_quality_and_replays_exactly() {
    let first = run_benchmark();
    let second = run_benchmark();
    assert_eq!(first, second, "benchmark replay must be deterministic");

    assert!(first["invalid_quality_cases"].as_u64().unwrap_or(0) >= 20);
    assert!(
        first["invalid_quality_abstention_rate"]
            .as_f64()
            .unwrap_or(0.0)
            >= 0.95
    );
    assert_eq!(first["replay_mismatches"], 0);
    assert_eq!(first["unsafe_ship_recommendations"], 0);
}

#[test]
fn benchmark_reports_all_six_removal_ablations() {
    let report = run_benchmark();
    let ablations = report["integration_ablations"]
        .as_object()
        .expect("integration ablation object");
    assert_eq!(ablations.len(), 6);
    assert!(ablations
        .values()
        .all(|value| { value["material_delta"].as_f64().unwrap_or(0.0).abs() > f64::EPSILON }));
}
