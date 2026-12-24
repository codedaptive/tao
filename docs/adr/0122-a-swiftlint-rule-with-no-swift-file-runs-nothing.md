# 0122. A SwiftLint rule with no Swift file runs nothing

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's question #15914. It follows from ADR 0112.
- Spec change:
  - SPEC-baseline, Which rules apply: the "No file the engine checks" bullet moves SwiftLint from the engines that
    walk the folder themselves (ruff, pylint, vulture) to the engines cctao hands their files (ShellCheck's group).
  - SPEC-engines-common, the SwiftLint silencer bullet: a rule that covers no Swift file does not run SwiftLint.

## What changes
- **Since ADR 0112, cctao names SwiftLint's files.** The run names every Swift file the rule covers, as git lists
  them (`run_swiftlint.rs:15-16`, and the file names are added at `:29`). So cctao knows when that list is empty.
  SPEC-baseline still put SwiftLint with the engines that walk the folder themselves, where cctao cannot tell.
- **An empty list runs nothing.** Given no file, SwiftLint lints the whole folder and ignores the rule's paths, so
  starting it would check files the rule does not cover. A rule whose paths match files but no Swift file is not
  run. A repository's own rule covers nothing. A baseline rule is not applicable, with the why "no file its engine
  checks". This is the outcome ShellCheck already has.
- **Unchanged:** a narrowed run with no file of the rule under the paths is still not applicable, with the why "no
  file of the rule under the paths given" (SPEC-engines, No file under the paths). A folder whose files git cannot
  list still fails the rule.

## Why
- Each spec line has to match what the code does. With SwiftLint in the folder-walking group, a rule with no Swift
  file would have been reported as clean after SwiftLint checked the whole folder. SPEC-baseline says such a rule is
  never plain clean.

## Not chosen
- **Leaving SwiftLint in the folder-walking group:** that would describe the runs before ADR 0112. Since that
  change, cctao has the list.
