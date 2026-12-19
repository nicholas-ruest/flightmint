# ✣ FlightMint

**Mint the smallest bounded test flight most likely to change an agent release decision.**

Agent-product teams repeatedly face the same painful moment: a candidate changed, yesterday's failures are relevant but incomplete, the release window is closing, and the full evaluation suite costs more time than remains. FlightMint imports a bounded release packet and recent failures, discounts duplicated evidence ancestry, spends a hard minute budget on decision-changing probes, rehearses findings, and exports a receipt-bound flight pack. It is a local-first planning application—not a test runner, release approval, safety certification, policy engine, or monitoring console.

![FlightMint workflow](docs/assets/workflow.svg)

![FlightMint desktop](docs/assets/desktop.png)

![FlightMint mobile](docs/assets/mobile.png)

## Enterprise integrations

| Project | Maintainer | License | Pinned release / revision | Executed role and source | Success / rejection proof | Capability lost if removed |
|---|---|---|---|---|---|---|
| [Dokimi](https://github.com/intel/dokimi) | Intel | Apache-2.0 | 0.3.0 · `5f1fdf2cba1836b456b1ed8bb61715676d052cec` | Same-day history-derived task and pre-spend lifecycle semantics in `probe-dokimi` | history produces typed probes; empty history rejects | no failure-derived candidates or same-week mechanism |
| [ADK Python](https://github.com/google/adk-python) | Google | Apache-2.0 | 1.40.0 · `497032f8c743fec477e190ee4bd75fdd5c8c3196` | Fresh bounded tool/network/config rejection families in `probe-adk` | supported family builds; unknown family rejects | no concrete boundary probes for changed agent capabilities |
| [Quicksand](https://github.com/microsoft/quicksand) | Microsoft | MIT | core 0.18.0 · `2b7bb5d59973c5e95dc4f2ce26fb6f995e783d6c` | Pull policy, saved-state identity, and non-overlapping mount envelope in `probe-quicksand` | valid digest-pinned envelope passes; overlap rejects | no executable rehearsal-envelope invariant |

## Official Ruvnet integrations

| Project | Maintainer | License | Exact revision | Executed role and source | Success / rejection proof | Capability lost if removed |
|---|---|---|---|---|---|---|
| [dspy.ts](https://github.com/ruvnet/dspy.ts) | Ruvnet | MIT | `200c03a47043b5d1303b631c5d7b4d29d9fe88fa` | Typed evaluation signatures and disjoint held-out split in `probe-dspy` | complete signatures pass; overlapping seeds reject | no declared calibration/evaluation separation |
| [code-mesh](https://github.com/ruvnet/code-mesh) | Ruvnet | MIT | `453d179a2f886ec49467a83a46124409c0e92d0c` | Capability dependency graph in `probe-codemesh` | closed graph passes; dangling edge rejects | no change-to-probe dependency boundary |
| [open-claude-code](https://github.com/ruvnet/open-claude-code) | Ruvnet | MIT | `bbf365f7d7f40d04fefa815d42f01cb44efa0e29` | Content-bound release checkpoint lifecycle in `probe-checkpoint` | complete manifest hashes; short manifest rejects | no source/release checkpoint binding |

These adapters are source-derived, bounded compatibility models. FlightMint does not claim to execute or equal the upstream Python, TypeScript, container, or agent runtimes.

## Customer journey

1. Load the built-in packet or paste a bounded JSON release packet (128 KiB maximum).
2. Set a hard 5–120 minute flight budget.
3. Mint a Rust-owned test flight. Evidence quality below 0.35 forces abstention; selected probes cannot exceed the budget.
4. Mark rehearsal findings, preserving the ordinal flight and the last accepted state when a hostile import fails.
5. Export a `flightmint.flight-pack/v1` JSON artifact carrying the exact Rust receipt.

![Flight selection](docs/assets/selection.svg)

## Frontier mechanism and measured ablation

The indispensable fresh boundary is Intel Dokimi 0.3.0, released 2026-12-18: history-derived tasks, pre-spend cost estimation, coverage checks, cache attribution, and a formal repository-batch lifecycle. FlightMint implements a **history-conditioned decision-value selector**:

`score = expected action flip × capability criticality × ancestry discount ÷ minutes`

The selector preserves a separately reported unexplained share and abstains when observed-history coverage plus bounded history depth produces quality below 0.35. Objective: maximize decision-changing probe recall under a fixed minute budget. Invariants: never exceed budget; never export an abstained flight; never treat repeated ancestry as independent; never reuse calibration fixtures for evaluation. Complexity is `O(p log p + p × c)` for `p` probes and `c` capabilities. Failure modes include wrong criticalities, missing history, misleading ancestry, authored cost estimates, and distribution shift. It does not predict production safety or authorize release.

The preregistered gate is at least +15 percentage points of decision-changing probe recall at equal budget, zero unsafe ship recommendations, deterministic replay, and at least 95% abstention on invalid-quality evidence. Twelve calibration fixtures set and freeze quality threshold `0.35`; 36 held-out cases use a separately authored target vector, and 20 invalid-quality cases exercise abstention. Current executed result: baseline recall `0.3333`, candidate recall `1.0000`, gain `+0.6667`, invalid-quality abstention `1.0000`, replay mismatches `0`, and unsafe ship recommendations `0`. Six removal ablations each expose a lost candidate or an invalid state that would otherwise be admitted. These are authored mechanism fixtures, not external validity evidence.

![Ancestry discount](docs/assets/ancestry.svg)

## Architecture

```mermaid
flowchart LR
  UI[Strict TypeScript presentation] --> WASM[probe-wasm]
  WASM --> APP[probe-app orchestration]
  APP --> I[Intake + manifest + history]
  APP --> C[Catalog + six integration adapters]
  APP --> S[Sensitivity + selector + budget]
  APP --> R[Rehearsal + receipt + export]
```

Rust owns all parsing, invariants, scoring, graph semantics, selection, rehearsal findings, restore validation, receipts, and export. TypeScript renders, transports user input, and downloads the Rust-produced pack. There is no handwritten runtime JavaScript. The workspace contains 22 executed first-party crates, 10 bounded contexts, 25 ADRs, and desktop/mobile browser journeys.

The context map is in [docs/ddd-contexts.md](docs/ddd-contexts.md); machine-checkable crate, ADR, and context inventories live under `inventories/`.

## Exact setup and verification

Requirements: Rust 1.85, `wasm-pack`, Node/npm, Playwright Chromium, `cargo-audit`, `xmllint`, and `rg`.

```bash
./scripts/validate.sh
```

For a development preview:

```bash
wasm-pack build crates/probe-wasm --target web --out-dir ../../pkg --release
npm ci --ignore-scripts
npm run dev
```

## Data, privacy, recovery

Input stays in the tab. Only the accepted derived `PlanResult` is stored in browser localStorage; raw packet text is not stored. localStorage is unencrypted and single-browser. Rust revalidates the complete receipt-bound flight, findings, integration evidence, checkpoint, and export before restored state is rendered. The parser denies unknown fields, bounds payload size and numeric ranges, and rejects dangling capability identities. A failed import or forged restore leaves no newly accepted state. Receipts provide deterministic tamper evidence, not authenticity, non-repudiation, or proof that upstream tests ran.

## Limits and non-claims

- Authored fixtures and source-derived adapters do not establish general release quality.
- Criticality, minutes, ancestry, and expected flip values are declared/derived inputs and may be wrong.
- FlightMint plans and exports tests; it does not execute upstream harnesses, containers, or live tools.
- It is not an approval, governance, audit, IAM, compliance, monitoring, or safety product.
- A ready-to-rehearse flight is not a ship recommendation. Human release authority remains external.

![Receipt lifecycle](docs/assets/receipt.svg)

MIT © 2026 Nicholas Ruest.
