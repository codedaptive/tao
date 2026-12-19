# 0066. procio is given its clock

- Date: 2026-12-19
- Decided by: the designer, on a spec-versus-code gap the public-docs lead found (Orc #9710), under Bob's house design
  rules 1 and 3 (2026-12-13) and milestone tao 1 (house-rule test clean-up).
- Spec change: SPEC-layers, "What the procio lane's crates hold" and a new "Owed" line:
  - procio waits on a timeout through the `Clock` it is given, and the program passes it host's clock;
  - until engines' wave 3, procio keeps a private copy of host's `SystemClock`. Then `procio::run` and procio's
    `Processes` take the `Clock` as a parameter, and the copy goes.

## Why
- The question was whether procio should use host's clock. It cannot. SPEC-layers says an implementation never
  depends on another workspace implementation, and that an implementation which needs another interface takes it as
  a parameter. procio needs `Clock` only for a timeout's deadline, so it takes one.
- Naming procio's copy as a second real clock was rejected. Its `now`, `sleep` and `wall_secs` repeat host's, and house
  rule 1 allows no duplicate.
- The copy cannot go today. Two engines source files call `procio::run` (`internal/check_host.rs`,
  `ruff/settings/ruff_settings_verdict.rs`). Making them pass a clock would need engines, a logic crate, to depend on
  host, which would add a breach to an allowlist that only shrinks. Wave 3 moves both onto `Processes`, which the
  program builds with host's clock, so the change follows that wave as one planned conversion with no bridge.
