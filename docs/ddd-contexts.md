# FlightMint bounded-context map

| # | Context / ubiquitous language | Aggregate root | Invariants | Events | Port | Code / tests |
|---|---|---|---|---|---|---|
| 1 | Release Intake: packet, release, accepted revision | `ReleaseIntake` | known fields; bounded budget/threshold; accepted revision only mutates after validation | `IntakeEvent` | `IntakeRepository` | `probe-contract`; invalid budget preserves state |
| 2 | Failure Memory: observed failure, ancestry, coverage | `FailureMemory` | unique failure identity; observed/authored partition retained | `HistoryEvent` | `HistoryPort` | `probe-history`; duplicate cannot overwrite |
| 3 | Probe Catalog: candidate probe, source, identity | `ProbeCatalog` | same identity cannot name conflicting capability | `CatalogEvent` | `CatalogPort` | `probe-catalog`; conflict rejected |
| 4 | Capability Graph: changed capability, dependency, epoch | `CapabilityMap` | closed nodes; no dangling edge; positive epoch | `GraphEvent` | `GraphPort` | `probe-codemesh`; dangling/zero epoch rejected |
| 5 | Evidence Economics: quote, reservation, hard budget | `FlightBudget` | reservation never exceeds limit; failed reservation is atomic | `BudgetEvent` | `CostPort` | `probe-cost`; preserved remainder test |
| 6 | Decision Sensitivity: action flip, unexplained share, abstention | `SensitivityMap` | values require quality ≥0.35; unknown share retained | `SensitivityEvent` | `SensitivityPort` | `probe-sensitivity`; weak evidence abstains |
| 7 | Test Flight: minted order, probe identity, revision | `TestFlight` | no abstained mint; order is a complete permutation | `FlightEvent` | `FlightRepository` | `probe-selector`; forged reorder atomicity |
| 8 | Sandbox Rehearsal: finding, outcome, closed run | `Rehearsal` | outcome belongs to flight; closed run immutable | `RehearsalEvent` | `RehearsalPort` | `probe-rehearsal`; foreign outcome rejected |
| 9 | Receipt Ledger: immutable release receipt, duplicate, conflict | `ReceiptLedger` | one digest per release; conflict never overwrites | `ReceiptEvent` | `ReceiptPort` | `probe-receipt`; conflict preservation test |
| 10 | Pack Export: versioned pack, eligibility, MIME | `ExportPack` | abstention cannot export; receipt is 64 hex bytes | `ExportEvent` | `ExportPort` | `probe-export`; blocked and verified paths |

## Context relationships

`Release Intake → Failure Memory / Capability Graph → Probe Catalog → Evidence Economics + Decision Sensitivity → Test Flight → Sandbox Rehearsal → Receipt Ledger → Pack Export`.

Integration crates are anti-corruption layers: Dokimi feeds the Probe Catalog; ADK supplies bounded boundary-family probes; Quicksand constrains Sandbox Rehearsal; dspy.ts separates calibration/evaluation; code-mesh implements the Capability Graph; open-claude-code binds release checkpoints. The `probe-app` crate is the application service and does not own domain rules.
