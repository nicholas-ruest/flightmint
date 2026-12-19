use probe_app::{demo_packet, plan};
use probe_rehearsal::{rehearse, Outcome};

#[test]
fn exported_pack_binds_rust_owned_rehearsal_findings() {
    let planned = plan(&demo_packet()).expect("demo plan");
    let first = planned.flight.probes.first().expect("selected probe");
    let outcome = Outcome {
        probe_id: first.id.clone(),
        failed: true,
        confidence: 0.9,
    };

    let finding_rate = rehearse(&planned.flight, &[outcome]).expect("valid rehearsal");
    assert!(finding_rate > 0.0);

    let pack = planned.pack.expect("exportable pack");
    assert!(
        pack.contains("rehearsal_findings"),
        "a marked finding must cross the Rust boundary and be bound into export"
    );
}

#[test]
fn foreign_rehearsal_finding_rejects_without_changing_receipt() {
    let planned = plan(&demo_packet()).expect("demo plan");
    let before = planned.receipt.clone();
    let foreign = Outcome {
        probe_id: "not-in-this-flight".into(),
        failed: true,
        confidence: 1.0,
    };

    assert!(rehearse(&planned.flight, &[foreign]).is_err());
    assert_eq!(planned.receipt, before);
}

#[test]
fn receipt_and_pack_bind_all_six_integration_contributions() {
    let planned = plan(&demo_packet()).expect("demo plan");
    let bare_flight_receipt = probe_receipt::digest(&planned.flight).expect("flight digest");
    let receipt = planned.receipt.as_deref().expect("plan receipt");
    let pack = planned.pack.as_deref().expect("plan pack");

    assert_ne!(
        receipt, bare_flight_receipt,
        "the receipt must bind integration evidence, not only the selected flight"
    );

    for integration in [
        "dokimi",
        "adk",
        "quicksand",
        "dspy",
        "code-mesh",
        "open-claude-code",
    ] {
        assert!(
            pack.to_ascii_lowercase().contains(integration),
            "missing receipt-bound contribution for {integration}"
        );
    }

    let serialized = serde_json::to_value(&planned).expect("plan serialization");
    let ablations = serialized
        .get("integration_ablations")
        .and_then(serde_json::Value::as_object)
        .expect("six measurable integration removal ablations");
    assert_eq!(ablations.len(), 6);
}
