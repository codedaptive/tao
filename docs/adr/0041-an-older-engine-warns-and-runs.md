# 0041. An engine older than tested warns and runs

- Date: 2026-12-11. Accepted, built after the stop on new work lifts.
- Decided by: Bob, 2026-12-11, through creator #7701 (question tao-older-engine, from creator #7661 item 3): "an
  engine older than the tested line, like a newer one, warns and runs (the newer-engine policy, ADR 0031, now covers
  older too); not available only when the engine lacks a flag or feature the rule uses, named in the message". The
  per-engine table of the oldest version with each flag, and an unreadable version running with a warning, are the
  designer's calls.
- Spec change: SPEC-engines-common, WO-engines-entry: "Older than tested warns and runs too" and "Not available only
  for a missing flag or feature" replace "Outside the range is not available". SPEC-report, The engines entry:
  `tested` is false for any version in no tested line.

## Why
- An outside agent on Debian found its git rules not available: git 2.47.3 is Debian's current release and cctao
  0.7.4 was tested with 2.56. git had every flag cctao passes long before 2.47. Exit 3 told the user to change their
  distribution's git for nothing.
- What breaks on an older engine is a flag or feature it lacks, so that is what is checked, and the message names
  it. The release notes give the version that added each, so the table is fixed in the code like the tested lines.
- A version cctao cannot read is no evidence either way. It runs with a warning, and a flag it rejects shows as
  that run's failure, which is never clean.
