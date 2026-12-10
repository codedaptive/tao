# 0032. The whole suite runs on Linux and on Windows

- Date: 2026-12-10
- Decided by: Bob, 2026-12-10, through creator #6519: "Run the test suite on Linux and Windows (gammaAI) so the
  README's platform line can drop 'macOS today'".
- Spec change: SPEC-platforms. "No Windows or Linux run" becomes "Run on Linux and Windows": the whole suite runs on
  Windows on gammaAI and on Linux at the commit a release is cut from. A platform is named as tested only once its
  run passed. This replaces ADR 0025.

## Why
- The README may claim only what the code does. Running the suite on each platform is what lets it name all three.
