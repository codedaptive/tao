# 0084. cli's library is the program's own, and its worlds are a test seam

- Date: 2026-12-23
- Decided by: the designer while Bob was away. It takes Coord-cli's pick (#13512), on Kong's review of cli's squash
  knmkluyl (#13510). Kong found nothing wrong and left the question to the designer.
- Spec change: SPEC-cli, Tests. It gains three points:
  - the items cli's `lib.rs` exports serve only `main.rs` and cli's own `tests/` suites;
  - the worlds (`CheckWorld`, `BaselineWorld` and `RulesWorld`, with their `real(...)` constructors) are the seam
    those suites drive, a test seam and not public surface;
  - a change to them needs no ADR.

## What a user sees
Nothing. cctao's commands, output, exit codes and files are what cli promises, and they do not change.

## Why
- **No other crate depends on cli.** It is the `program` kind (SPEC-layers). Its library exists so that a thin
  `main.rs` and the end-to-end suites (`tests/world`, `tests/validation`, `tests/install`) can call it.
- **The exports have to be `pub` anyway.** Each file under `tests/` is a separate crate, so whatever the suites call
  must be `pub`. Being `pub` here does not make an item an interface another zone relies on.
- **The suites need the worlds.** The real worlds' constructors take the ports the program builds. `real(ports,
  report_ports)` and `real(ports, home, report_ports)` changed with report's ReportPorts (ADR 0080), and that
  change is cli's to make.

## Not chosen
- **Naming each world's signature in SPEC-cli:** that copies the code into the spec, and the copy goes stale the next
  time a constructor changes.
- **Hiding the worlds behind a test-only feature:** it would add a build switch the suites need, for no reader the
  switch protects.

## Later
When house@3's `tm-change-public-without-spec` is built (SPEC-baseline, pending ADR 0043), a program crate's
library is outside its scope, for the reasons above.
