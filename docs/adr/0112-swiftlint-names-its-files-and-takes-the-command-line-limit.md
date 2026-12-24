# 0112. SwiftLint names its files and takes the command-line limit

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' picks (#15277, engines-tao4-silencers part B, both
  coded meanwhile). Both picks are taken.
- Spec change:
  - SPEC-engines-common, "No silencer is honoured unseen": SwiftLint's `excluded` and `included` are turned off by
    naming every Swift file the rule covers, with no `--force-exclude`. The RuboCop line says plainly that a subfolder
    config's todo file and `Exclude`s are refused, and that the subfolder config is not dropped with `--config`.
  - SPEC-engines, the batching bullet: SwiftLint is named beside mypy, Clang-Tidy, ShellCheck and PHPStan.

## What changes
- **SwiftLint.** ADR 0107 turns a silencer off where a switch or value can. SwiftLint 0.65.1 lints a file it is named
  and ignores `excluded` for it unless `--force-exclude` is passed, so naming every covered Swift file (as git lists
  them) turns `excluded` and `included` off.
  - SwiftLint cannot narrow (ADR 0014), so its run is never batched. A run whose command line would pass 32,767
    characters is Failed before SwiftLint runs, with vulture's why, on every OS (ADR 0092, ADR 0110).
  - A folder whose files git cannot list now fails the rule. Before, SwiftLint walked the folder with `excluded` in
    force. A failed listing already fails every rule that needs it (ADR 0071).
- **RuboCop.** The line said a subfolder config's todo file and `Exclude`s "are handled as the rule folder's are".
  The rule folder's are refused (the todo file, a cop `Exclude` beyond rubocop's stock list, and an `AllCops`
  `Exclude` or `Include` that leaves out a covered file), so the subfolder's are refused too, as the lead built it.
  The wording now says so.

## Why
- **Turned off comes first** (ADR 0107), and naming the files is the switch SwiftLint has.
- **One limit, every OS** (ADR 0092). An unbatched run past it fails rather than run differently by OS.
- **`--config` is not a switch for RuboCop's subfolder silencers.** rubocop 1.93.0 then reads no subfolder config at
  all (`config_store.rb:68`). That would drop every setting there, not only its silencers, and change what the rule
  checks.

## Not chosen
- **Passing SwiftLint's list with `--use-script-input-file-lists`** (SCRIPT_INPUT_FILE_* variables, not the command
  line). It would lift the limit for a large Swift repository. It is new work outside the milestone in hand and goes
  to the next review, with whether SwiftLint's lint run could be batched.
- **`--config` for RuboCop's subfolder configs** (above).
