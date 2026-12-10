# 0031. An engine newer than tested warns and runs

- Date: 2026-12-10
- Decided by: Bob, 2026-12-10, through creator #6519: "An engine version newer than tested should warn and run, not
  exit 3 (all four readers: a weekly ruff update breaks every check)". The warning's form is the designer's.
- Spec change: SPEC-engines-common, Tested versions only. A version above the newest tested line runs. Each command
  gives one stderr warning per engine, and the report marks the engine `"tested": false`, or `(untested)` in text. A
  version older than the newest line and in no listed line, or one that cannot be read, stays not available.
  This replaces part of ADR 0015.

## Why
- Engines release often. Refusing a newer one turned every engine update into a broken check until a cctao release
  caught up. Running with a warning keeps the user working and still says the answer is unproven.
- An older untested version keeps the refusal: no release of cctao will ever be tested on it.
