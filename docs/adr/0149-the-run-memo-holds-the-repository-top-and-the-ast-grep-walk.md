# 0149. The run's memo holds the repository top and the ast-grep walk

- Date: 2026-12-27
- Decided by: the designer while Bob was away, on Orc-Tao's recommendation (#18747) for
  engines-perf-ast-grep-precheck (Coord-engines #18745), milestone tao 5. Kong asked for this ADR.
- Spec change: SPEC-engines, WO-engines-1. Two new bullets after the listing bullet, and the `ProbeMemo` line; a
  sub-bullet under the first for a folder an engine is launched with.

## What changes
- The run's `ProbeMemo` also holds, by folder, the repository top (`tops`) and the files ast-grep is handed
  (`walked`). Each is asked at most once per folder per memo. A failed answer is remembered as the same failure.
- Each ast-grep rule's YAML is read for its languages once per rule, not once per file.
- A memo is never used after a `Repo::init` at a folder it answered for.
- Added the same day (Orc-Tao #18901, Coord-engines #18899, a severity 2 FIX-FORWARD on engines-ff-mypy-home): where
  an adapter gives an engine the top as a folder (sqlfluff's `HOME`, mypy's config-search top), it resolves the
  memo's top again through `Files::resolve_dir` at each launch, asked fresh, and falls back to the rule's folder when
  it no longer resolves (engines `top_or_folder.rs`). The held top was resolved at listing (engines `repo_top.rs`
  holds git's top resolved on disk, or the failure of either step), and the folder may be gone by the time the
  engine starts. Two rules can then be given different folders only when the disk changed between their launches.
  The resolve is a path lookup, small beside the engine's own start. Not chosen: using the held top at launch
  without checking it, which would keep every rule on one answer, but possibly a folder that is gone.
- Corrected the same day (Kong #18920, Orc-Tao #18926): the first wording of the addition said the memo holds git's
  answer, not the disk's. The code holds the resolved top, and a failure there is held too: a top that failed at
  listing falls back to the rule's folder at every launch, without asking again. That matches the rule above that a
  failed answer is remembered as the same failure, and the rule's folder is the safe answer. The text now says what
  is built, so the Windows proof at engines bacec8b8 stands.

## Why
- **Speed.** On Tao's own repository at v1.2.0, the whole rise in develop's own time over 1.2.0 was the ast-grep
  check that runs before the engine (2ba2614b). It parsed each rule's YAML once per file (about 3.7 s), and asked
  git for the top and the walk again for each of the 25 rules (about 2.0 s), from Orc-Tao #18640 and cli ledger
  notes/cli-perf-breakdown/handback.md.
- **One answer per run.** The listing already works this way (ADRs 0127 and 0135): the no-file check and the run
  judge the same answer, and a failure fails every rule that needs it alike. The top and the walk follow the same
  rule.
- **The init line keeps the memo honest.** A memo answers for a folder as it was. `Repo::init` changes what the top
  and the listing are, so a memo made before it must not answer after it. Today the one `Repo::init`, cli's
  `make_folder`, runs before the run's memo is made, so nothing changes in the code.

## Not chosen
- **Folding the check into `hits_ast_grep`'s own file list.** It would move the no-file outcome behind the
  not-available one: a rule with no file of its language on a machine without ast-grep would read "not available"
  where today it reads "no file its engine checks". Coord-engines' lead rejected it for that reason.

## Found work, not done here
- repo-git keeps its own per-folder cache of the top (repo-git `probe_memo.rs:7`), so the top is now remembered in
  two layers. House design rule 1 wants one owner for that answer. Removing one cache touches procio's repo-git and
  is not needed for tao 5, so it goes to Orc-Tao's found-work list.
