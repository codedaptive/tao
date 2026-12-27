# 0148. An unchanged path takes its base text from the working tree

- Date: 2026-12-27
- Decided by: the designer while Bob was away, on Orc-Tao's recommendation (#18670) for report-perf-base-reads
  (Coord-report #18669), milestone tao 5.
- Spec change: SPEC-report. The public comparison section, and WO-report-3's "A finding's key" and test list.

## What changes
- `keep_caused` reads a base file a key needs at the base commit only when the Repo's `changes` from the base names
  its path.
- A path `changes` does not name is one git calls unchanged. Its base text is the head's text, from the working
  tree through `Files::read_no_follow`. Nothing is read at the base for it.
- `changes` names a path when it lists the path or a folder above it. A folder swapped for a link is listed as
  the folder alone, and its files must still be read at the base, or their findings would stop being new
  (Coord-report #18674, Orc-Tao #18675).
- `changes` also names a rename's old path (Renamed from). A renamed file's base findings sit at the old path, and
  the base read there gives the text their keys need, or the renamed file's findings would come out new (Kong
  #18705, Orc-Tao #18712).
- A path whose working-tree read finds a link on the way (`FileError::Link`) is read at the base as a changed path,
  whatever `changes` says. On Windows, with `core.symlinks` off, git follows a junction, so a folder swapped for a
  junction is not in `changes`, while on macOS the same swap is a type change git names. Without this rule, the
  findings under the swapped folder were new on macOS and not new on Windows (report xrzupnnm, Windows suite at
  f74b7311, `no_follow_windows.rs:43`; Orc-Tao #18725). The head read is already made, so the rule costs no git call.
  An unchanged link still reads empty on both sides, since the base read of a link gives no bytes.
- When the working-tree read of an unchanged path gives no bytes (it fails, or the path lies outside the top), the
  head's text is empty too, so the base text is empty and the keys meet. A base read there would set real text
  against the empty head text and make every head finding in the file new. Report's lead had proposed that base
  read, and Orc had recommended it (#18675); the designer chose the empty text for that reason.

## Why
- **Speed.** On tao 5's generated fixture, reading each base-finding file at the base was 98% of develop's own time:
  2,041 git runs (Orc-Tao #18640, cli ledger notes/cli-perf-breakdown/handback.md). A file the change did not touch
  needs no base read.
- **It is the change git reports.** `changes` compares the base with the working tree (ccvcslib `git_changes`, `git
  diff <base>`). The added-lines mode and the house rule's change list already use that view. "New violations only"
  means what the change made, and a file git calls unchanged had nothing made in it.
- **It fixes a false finding.** The two texts differ only where git calls a file unchanged while its working-tree
  bytes differ from the base blob. A file with the `ident` attribute is one case: the blob holds `$Id$`, the working
  tree holds the expanded line, and today a finding on that line is reported as new with no edit at all. Other cases
  are LFS pointers, smudge filters, and entries marked skip-worktree or assume-unchanged.

## The cost
- A finding in a skip-worktree or assume-unchanged file that has real local edits stops counting as new. The user
  told git to ignore those edits, so git's diff and the house rule's change list already leave them out, and the
  report now agrees with both.

## Not chosen
- **Keeping the base blob's text through a faster read**: one tree listing and one batched blob read for many
  paths. It needs a new `ports::Repo` method in SPEC-layers, and it would keep the false `ident` finding. It stays
  open as a speed step if tao 5's target is not met without it.

## Unchanged
- A path `changes` names (added, modified, deleted, renamed or copied) is read at the base as before, and a failed
  read is still `ReportError::Vcs` (ADR 0138).
- Neither side follows a link (ADR 0064, ADR 0080). A link unchanged since the base reads as empty text on both
  sides, now through `Files::read_no_follow` on both.
