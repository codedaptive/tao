# 0107. No silencer is honoured unseen

- Date: 2026-12-24
- Decided by: the designer while Bob was away, in milestone tao 4. engines' controls sort found that the merge,
  import and restore SPEC-engine-settings promises other engines were never built (A4). Orc sent it for a rating
  (#15072 item 3), and engines listed each silencing or narrowing setting with what cctao does with it (#15174).
- Spec change: SPEC-engines-common gains "No silencer is honoured unseen". Each way an engine has to silence a finding
  or leave out files outside the rule file is turned off, else refused, else stated as a limit. It also lists the
  settings honoured unseen when the rule was written.

## What changes
- Most engines already followed this, one engine section at a time. For example, ESLint, RuboCop, stylelint,
  sqlfluff and hadolint turn their inline comments off, and mypy, dart, actionlint and gitleaks refuse their config
  silencers. The rule was never written down, so some settings slipped through. Among them were golangci-lint's
  exclusions, pylint's ignore lists, SwiftLint's `disabled_rules` and `excluded`, clippy's `[lints]` allow, and a
  RuboCop config in a subfolder.
- Each of those now takes the first treatment that applies.

## Why
- **The rule file is the only home for an exception, and every report counts the exceptions in force**
  (product.md). A setting the engine honours and cctao never sees hides findings from that count. Rated severity 2
  for config-file settings, since nothing in the code shows them. Comments in the code are visible where they sit,
  and the baseline sets report many of them, so those are severity 3: turned off where a switch exists, else
  stated.
- **The order of the three** keeps the most findings. Turning a setting off loses nothing. A refusal stops only the
  rules the setting touches. A stated limit is the last resort, for what cctao cannot see before the run.

## Not chosen
- **Building ruff's full merge, import and restore for every other engine now** (Bob, 2026-12-10, "where it
  applies"): it is a feature, not a fix. It is listed for Bob's next review. Until then, this rule keeps the counts
  honest.
- **Leaving each case to its engine's section alone:** that is how these slipped through.
