# 0124. A failed clippy build keeps the compiler's errors

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's question #16157. It follows creator #16147 (Wuji #23616)
  and Orc's trace (`Orc-Tao/ledger/reports/creator-16147-trace-and-tao4-map.md`, section 1). Orc's pick (A) is
  taken. The order by member is Director's correction (#16159, through Orc #16161), made before this ADR was
  published.
- Spec change: SPEC-engines, WO-engines-2..6. A new bullet says what a failed clippy build's Failed text holds.

## What changes
- **What was lost.** Dan's alpha run (`run/queue/20261224-220321-0e6454.log`) had eight clippy rules Failed with
  exit 101. Each `stderr_tail` held only cargo's `error: could not compile ...` lines.
  - With `--message-format=json`, rustc's error goes to stdout as a `compiler-message` record, which carries the
    member, the file, line and column, the code and the message.
  - engines read that record and then dropped it: `clippy_records.rs:20` gives "the build failed", and
    `parse_failed.rs:5` keeps stderr alone.
- **What the text holds now.** It is cargo's stderr, then one line per error-level `compiler-message`:
  `<member>: <file>:<line>:<col>: error[<code>]: <message>`.
  - The same line is written once.
  - The lines go by member, then by error: every failed member's first error line, then every member's second, and
    so on. creator asked for the file, line and primary message of each failed member. In the order printed, one
    member with 18 errors would push every other failed member out of the text.
  - After 18 lines, a `+N more` line takes the place of the rest.
  - The errors come last, so the report's 20-line `stderr_tail` keeps them.

## Why
- docs/reference/OUTPUT.md:222 already promises that `stderr_tail` is what explains the failure. For a failed build,
  cargo's closing lines explain nothing; the compiler's error does. This makes the text keep that promise, with no
  change to the JSON shape and nothing new for any consumer of the report.

## Not chosen
- **A structured `diagnostics` array on each failed entry** (Orc's option B). It changes the `--json` shape
  (SPEC-report, OUTPUT.md, report and cli). It is worth doing only if Dan's landing code must read the fields as
  data rather than print them. That question has gone to Dan's land lane through creator. If the answer is yes, it
  is a later decision with its own ADR.
- **A general rule for every engine that prints its diagnostics to stdout while stderr holds something**
  (`parse_failed.rs:5`): no other engine has shown this loss yet. Only clippy gets the line.
