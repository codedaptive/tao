# 0150. A narrowed run lists a tracked file not in the working tree as skipped

- Date: 2026-12-27
- Decided by: the designer while Bob was away (decision needed tao 18855), confirming the pick Coord-engines made
  (#18876) and Orc-Tao confirmed (#18878, #18879) for engines-narrow-sparse-absent, with three refinements below.
  Creator's plain-sparse observation (creator/tao-sparse-observation-20261227.md; creator #18855) raised it.
- Spec change: SPEC-engines WO-engines-narrow, a new bullet after "No file under the paths". SPEC-engines-common,
  ShellCheck's files and the skipped-script bullet. SPEC-report `skipped`. SPEC-cli Skipped files.

## What was wrong
`cctao check a b`, where `b` is tracked but not in the working tree (skip-worktree in a sparse checkout, or deleted),
checked `a`, said nothing of `b`, and exited 0 with nothing skipped. A named file went unchecked and unmentioned, so
the run read as covering it. `b` alone already gave not applicable. The spec disagreed with itself:
- SPEC-engines' no-file check lists a narrowed rule's files as tracked (and untracked but not ignored);
- SPEC-engines-common's ShellCheck listing hands over no skip-worktree file, a stated limit, and the shared listing
  (engines `checked_out.rs`) keeps only checked-out entries for every engine;
- SPEC-engines says a run that checked nothing is never clean.

## What changes
- On a narrowed run, a tracked file under the paths whose index entry is not checked out is still never handed to an
  engine. It goes in `skipped`, once for each narrowed rule whose files would include it, with an unchanged exit code.
- A rule whose only files under the paths are such files is not run. Its outcome stays not applicable, exit 0, with
  the entries naming the files. It is not Failed: Failed for "every file skipped" is for files an engine was given.
- A whole run is unchanged.

## Refinements to the pick
1. **Two whys, by ccvcslib's state.** `LeftOut` (git's skip-worktree, a sparse cone) gives `git marks it
   skip-worktree; no engine was given it`, true whether or not the file is on disk. `Missing` (deleted, or outside a
   jj sparse folder, which sets no skip-worktree bit) gives `tracked but not in the working tree; no engine was given
   it`. The pick had the second why for both, which is false for a skip-worktree file that is on disk, and the
   user's fix differs: widen the sparse checkout, or restore the file.
2. **Per rule, judged by path.** A `skipped` entry names its rule. A rule takes the file when the tests its listing
   makes on a path (scope, extensions or names, ast-grep's dot-part exclusion) take it. A rule that needs the file's
   contents to judge it (ShellCheck's extensionless scripts, by their first line) gives no entry, as SPEC-engines-common
   already leaves out a script it cannot read.
3. **The whole-run line is stated.** Naming the rule file's folder is a whole run (SPEC-cli), so it adds no entry.

## Why
- **"Not available" is never "clean"** (product rules), and SPEC-engines already holds that a narrowed rule that
  checked nothing is not clean. A file the user named that was not checked must say so.
- **`skipped` is the place for it.** It already lists a rule's files that were not checked, with a why, and it never
  sets an exit code (SPEC-cli, SPEC-report). The entry needs no new report field and no new git call: the listing memo
  keeps every tracked entry with its state.
- **Only narrowed runs.** Naming a path is the user asking about it. A whole run in a sparse checkout would otherwise
  list every file outside the cone on every run; there the skip-worktree limit stands, as ENGINES.md states it.
- **Missing counts as well as left out,** because ccvcslib cannot tell a deleted file from one outside a jj sparse
  folder, and the second is the same hole as git's sparse cone.

## The cost, held for Bob
- A tracked file deleted in the working tree but not staged, under the paths of a narrowed run, gets an entry, though
  there is nothing to check. Under `--base` that deletion is the change itself. The entry is true and sets no exit
  code, but it is noise.
- A whole run in a sparse checkout still says nothing of the files outside the cone.

## Not chosen
- **Handing the file to the engine.** It is not on disk, or skip-worktree marks it as not the user's to check; the
  stated limit stands.
- **Failing the run, or a new exit code.** A sparse checkout is a normal state, and `skipped` already carries "not
  checked" without changing the exit code.
- **Accounting for every named path** (a typo, an ignored file). Neither is a file of any rule, so no rule can say it
  went unchecked; alone each already gives not applicable.
