# Local validation receipt

- Completed: 2026-12-18 22:02:33 EST (America/Toronto)
- Fixed command: `./scripts/validate.sh`
- Result: PASS
- Rust: `rustc 1.85.0 (4d91de4e4 2025-02-17)` / `cargo 1.85.0`
- Node/npm: `v22.23.2` / `10.9.8`
- wasm-pack: `0.15.1`
- Inventory: 22 workspace crates, 20 qualifying production crates, 2,101 Rust lines, 38 Rust tests, 25 accepted ADRs, 10 DDD bounded contexts
- Frontend: 4 Vitest tests, real ESLint, strict typecheck, production build, production audit with zero vulnerabilities
- Browser: 8 Playwright executions across desktop/mobile; finding/export, hostile-import preservation, Rust-revalidated hostile restore, keyboard/focus, reduced motion, overflow, and browser-fault assertions
- Benchmark: 12 calibration, 36 disjoint held-out, 20 invalid-quality; baseline recall 0.3333, candidate recall 1.0000, gain 0.6667, invalid-quality abstention 1.0000, replay mismatch 0, unsafe ship recommendations 0
- Desktop screenshot SHA-256: `4682dad4664daad88c895ecfa31697b7b07cc757bc3d39188cdf5d876e6662de`
- Mobile screenshot SHA-256: `fb74e2996aec83de4bb6023f1c72171616251fe28bc2131c8c7b09834c58e8af`
- Benchmark result SHA-256: `354342a8938aa3fad9f881c39a9a582754912bd74c94739dcc6e743c5b103256`

The source-derived integration adapters model bounded semantics; this receipt does not claim upstream runtime equivalence, external benchmark validity, or release authority.
