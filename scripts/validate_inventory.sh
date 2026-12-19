#!/usr/bin/env bash
set -euo pipefail

workspace_count="$(find crates -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')"
test "$workspace_count" -eq 22
test "$(find docs/adrs -name 'ADR-*.md' | wc -l | tr -d ' ')" -eq 25
test "$(rg -l '^Status: Accepted$' docs/adrs/ADR-*.md | wc -l | tr -d ' ')" -eq 25
for word in Context Alternatives Decision Tradeoff Consequence Validation Non-claim; do
  test "$(rg -l "$word" docs/adrs/ADR-*.md | wc -l | tr -d ' ')" -eq 25
done

rg -q '"qualifying_count":20' inventories/crates.json
rg -q '"qualifying_count":25' inventories/adrs.json
rg -q '"qualifying_count":10' inventories/contexts.json

qualifying=(probe-contract probe-ingest probe-history probe-manifest probe-catalog probe-ancestry probe-cost probe-sensitivity probe-selector probe-lifecycle probe-dokimi probe-adk probe-quicksand probe-dspy probe-codemesh probe-checkpoint probe-rehearsal probe-receipt probe-export probe-app)
for crate in "${qualifying[@]}"; do
  lines="$(find "crates/$crate" -name '*.rs' -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')"
  test "$lines" -ge 18 || { echo "$crate is thin: $lines lines" >&2; exit 1; }
  rg -q 'pub (fn|struct|enum|trait|const)' "crates/$crate/src"
  rg -q '#\[test\]' "crates/$crate/src"
done

for symbols in ReleaseIntake:IntakeEvent:IntakeRepository FailureMemory:HistoryEvent:HistoryPort ProbeCatalog:CatalogEvent:CatalogPort CapabilityMap:GraphEvent:GraphPort FlightBudget:BudgetEvent:CostPort SensitivityMap:SensitivityEvent:SensitivityPort TestFlight:FlightEvent:FlightRepository Rehearsal:RehearsalEvent:RehearsalPort ReceiptLedger:ReceiptEvent:ReceiptPort ExportPack:ExportEvent:ExportPort; do
  IFS=: read -r aggregate event port <<<"$symbols"
  rg -q "pub struct $aggregate" crates
  rg -q "pub enum $event" crates
  rg -q "pub trait $port" crates
done

rust_lines="$(find crates -name '*.rs' -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')"
rust_tests="$(rg -c '#\[test\]' crates -g '*.rs' | awk -F: '{sum += $2} END {print sum}')"
test "$rust_lines" -ge 1500
test "$rust_tests" -ge 30
echo "inventory: $workspace_count crates, $rust_lines Rust lines, $rust_tests Rust tests, 25 ADRs, 10 contexts"
