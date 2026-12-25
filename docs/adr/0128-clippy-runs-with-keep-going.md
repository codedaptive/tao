# 0128. clippy runs with --keep-going

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's question #16228. It follows ADR 0126 and creator's need
  (#16187, #16218) for one diagnostic per failed member. Orc's pick (a) is taken.
- Spec change: SPEC-engines.
  - The clippy row's command gains `--keep-going`.
  - The failed-clippy-build bullet says which members report.

## What changes
- **Before:** `cargo clippy --all-targets --message-format=json --quiet` stops starting new jobs after the first
  member fails. In a workspace whose members fail on their own, the members cargo never reached printed no error, so
  ADR 0126's "every failed member" covered only the members reached.
- **Now:** `--keep-going` builds every member that can build. Each broken member reports its errors.
  - A member that depends on a broken member still cannot build, and prints no error of its own. Its dependency's
    error is the one that explains it.

## Why
- **creator's need** is one diagnostic per failed member, whatever the count. Without `--keep-going`, which members
  report depends on the order cargo schedules jobs in.
- **What it costs:**
  - a passing build runs as before;
  - a failing build takes longer, and the rule is Failed either way;
  - `--keep-going` is a stable cargo build option since cargo 1.74, older than the tested toolchain line. The engines
    lead confirms that `cargo clippy` takes it on the tested line before coding, as for any engine flag.

## Not chosen
- **Leaving the command and stating that errors cover only the members cargo reached** (Orc's option b): the report
  would vary with cargo's job order, and it would miss broken members that creator needs reported.
