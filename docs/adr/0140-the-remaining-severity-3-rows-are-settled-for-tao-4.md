# 0140. The remaining severity 3 rows are settled for tao 4

- Date: 2026-12-27
- Decided by: Bob, through creator #17946 (2026-12-27): "Proceed with your recommended scope for milestone 4,
  including stable case-sensitive matching, no arbitrary new limits, documented single-user state and regular rules
  files. Keep new policy restrictions configurable per Bob. A disabled SwiftLint check must stay visibly uncertain in
  human and machine output, never counted as passed." This approves Director-Tao's recommendations in #17944,
  relayed by Director-Tao #17947. It answers question tao4-sev3-list. The designer wrote the spec text while Bob was
  away.
- Spec change:
  - SPEC-rules, WO-rules-2: matching keeps case; a rule whose kits declare no paths is a Problem; the rule file's
    limits.
  - SPEC-procio, WO-procio-3: what procio does not bound or clean up.
  - SPEC-cli: `--rules` takes a regular file; a `..` in a path argument is resolved as text; an argument that is not
    UTF-8 is a usage error, and there is no `--`; the next-step line at exit 0 names uncertain entries; the state
    folder serves one user.
  - SPEC-platforms, The home folder: a HOME that is not absolute.
  - SPEC-report, `uncertain`: a refusal outranks an entry, and an entry never reads as passed.
  - SPEC-engines-common, SwiftLint: points to both.

## What changes
- **Rule files.** Globs and exception paths match with case kept, on every file system. A rule whose named kits
  declare no paths is a Problem, while an unused empty kit is a placeholder and stays allowed. The rule file gets no
  new limit: its two library limits are stated, and `expires` may lie in any year.
- **Processes.** procio keeps its defaults: no timeout unless the caller gives one, output captured in full, and the
  group or job killed only past a deadline. Each is now a stated limit. A process left running after a run that ends
  in time, or one that leaves the group or job, is not cleaned up.
- **Arguments and the home folder.** `--rules` takes only a regular file, which may lie outside the repository. The
  code already refuses any other kind before reading it, as a rule file it cannot read (Director-Tao #17952), so the
  spec now states that. `..` stays a text step. An argument that is not UTF-8 becomes a usage error, exit 2. Until
  now cli put the replacement character in place of its bad bytes (`main.rs:4`, Orc-Tao #17949). A path starting
  with `-` is written `./-name`, with no `--`. A HOME that is not absolute makes `cctao check` keep nothing, with one warning, and makes `cctao stats`
  and `cctao state` stop with exit 2, as install and uninstall already do.
- **The state folder** keeps its stated limit (ADR 0020) and is now said plainly to serve one user, one install or
  uninstall at a time. Install and uninstall still stop with exit 1 on a change they detect.
- **A SwiftLint check turned off under another name** stays an `uncertain` entry, in text and in `--json`. The exit
  code is unchanged. Two lines are new:
  - a refused subfolder config fails the rule, which gives no entry;
  - at exit 0, the next-step line names the uncertain entries instead of saying `nothing to do`.

## Why
- **The same answer everywhere.** A case-insensitive Mac and a case-sensitive CI runner must agree on what a glob
  covers. Matching with case kept is the one rule both can follow.
- **A rule must not switch itself off unseen.** A rule limited to empty kits checks nothing and says nothing. An empty
  kit that no rule uses harms nothing, and repositories keep such kits as placeholders.
- **No limit without a measure.** Nobody has measured a rule file or an engine's output that hurt. A ceiling chosen
  now would be arbitrary. One added later is a setting, and passing it is an error, never a cut that reads as clean.
- **Killing on success, or chasing processes that left the tree,** would kill helpers an engine meant to leave, such
  as a build server, and would need mechanisms the platforms do not share.
- **A pipe or a device given as `--rules` could block the read.** A rule file is a regular file.
- **Nothing replaced in an argument.** A path with a replaced character names a different path, so a check could run
  on files the user did not name.
- **"Never counted as passed."** `nothing to do` was the one line that read a run as passed. With an uncertain
  entry, the run was not checked clean, and the line now says so. The exit code stays the result of what was checked
  (ADR 0137), so a caller that wants to stop on uncertainty reads `counts.uncertain`.
- **A refusal is stronger than an entry.** A refused rule is Failed and sets its own exit code. Adding an entry for
  it would say less than the failure already says.

## Not chosen
- **Matching without case on a case-insensitive volume.** The same rule file would give different answers on
  different machines.
- **An exit code for uncertainty.** It is ADR 0137's choice, and #17944 keeps it.
- **Reading SwiftLint's names at run time** (`swiftlint rules`). It would close the alias gap, but it is a new
  feature, deferred.
- **A lock or folder-relative opens for the state folder.** No loss has been seen, and std gives neither on every
  platform.

## Open
- **"Keep new policy restrictions configurable per Bob."** Bob requires every refusal cctao imposes to have its own
  override, with defaults unchanged (creator #15253, #17149). Two refusals here are new: `cctao stats` and `cctao
  state` stopping on a HOME that is not absolute, and `cctao check` keeping nothing on such a HOME. The regular-file
  `--rules` is not new. A Problem, the empty-kit rule among them, is an error in what the user wrote, not a refusal,
  and so is an argument that is not UTF-8.
- Where these settings are set is open point 1 of question tao-rule-overrides-5. Neither can be set in the rule file,
  since a repository's rule file must not turn off a guard on the user's home.
- Until that is answered, the two are built with their defaults, and each gets its setting when Bob's override
  section is saved.
