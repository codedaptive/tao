# 0137. Uncertain coverage is listed in the report, apart from a clean result

- Date: 2026-12-26
- Decided by: Bob, through creator #17371 and #17372 (2026-12-26): "Proceed with explicit coverage reporting for
  unmapped SwiftLint aliases and unavailable Git comparisons. Keep documented state concurrency limitation visible
  and retain the stop on detected changes pending Bob's disposition. Continue engine work independently." Relayed by
  Director-Tao #17373, from Director's assessment (moot ce49cd9d). The designer wrote the spec text while Bob was
  away.
- Spec change:
  - SPEC-report, WO-report-1: a new list, `uncertain`, with `counts.uncertain` and the counts line's `Q uncertain`.
    It names two kinds of entry.
  - SPEC-report, Added lines: the stated limit of ADR 0109 is now listed in the report.
  - SPEC-engines-common: the SwiftLint line (ADR 0125) and the git diffs line (ADR 0109) point to the list.
  - SPEC-cli, `cctao check`: the list, beside skipped files.

## What changes
- **Two stated limits were silent in the output.** Both were stated only in the docs (ENGINES.md and OUTPUT.md):
  - a SwiftLint subfolder config that turns the check off under another name SwiftLint accepts (ADR 0125);
  - a changed file that git gives no added lines, because of a `.gitattributes` `-diff`, `binary` or `diff=` driver
    (ADR 0109).

  A run that met either one printed the same as a clean run.
- **Now each is listed in the report,** one entry per place, with a why that names what cctao cannot tell. A rule
  with no finding and an entry there reads as unverified, not clean.

## Why
- **"Not available" is never "clean" (the product rules), and an uncertain check is the same in kind.** The rule ran,
  but cctao cannot show it checked what it was asked to. The user must see that, not infer a pass.
- **Each entry is built from what cctao already reads.** cctao reads the subfolder config's `disabled_rules` to
  refuse the exact name, and the added-lines filter already has `changes` and `added_lines`. No new engine run and
  no new library call are needed.
- **The list is broad on purpose.** cctao holds no list of SwiftLint's other names, so every other name in a
  subfolder's `disabled_rules` is listed. git does not say why it gave no added lines, so a file with only removed
  lines is listed too. A false entry costs a line. A missing one would let a silenced check read clean.
- **The counts line shows it, `0` included,** as it shows `U unverified`. That is the line an agent reads by default,
  so the uncertainty is seen without `--json`.

## Not chosen
- **An exit code of its own.** The rule's other files were checked, as with a skipped file (ADR 0042). The exit code
  stays the result of what was checked, and a caller that wants to stop on uncertainty reads `counts.uncertain`.
- **Failing the rule.** That would stop a repository whose subfolder turns off an unrelated SwiftLint rule. It is the
  blanket refusal ADR 0125 turned down.
- **Reading SwiftLint's names at run time** (`swiftlint rules`), or passing git an empty attribute source. Either
  closes its gap. The first is a new feature, and the second waits on ccvcslib (SPEC-engines-common, git diffs). When
  one lands, its kind of entry goes.

## Unchanged
- The state-folder race (ADR 0020) stays a stated limit, listed for Bob (question tao4-sev3-list). Install and
  uninstall still stop with exit 1 when they detect a change, until Bob rules on it.
