# 0136. Every engine declares whether it takes a config, and three diagnostics stand as the code gives them

- Date: 2026-12-26
- Decided by: Bob, through creator #17334 and #17335 (2026-12-26): "Accept the three documented diagnostics where
  outcomes and cause remain accurate. Require explicit config support declarations for new engines." Relayed by
  Director-Tao #17337 and Orc-Tao #17339. The designer wrote the spec text while Bob was away.
- Spec change:
  - SPEC-engines, the `config` bullet: every engine's entry declares whether it takes a rule config, in a field each
    entry must fill. The list of engines that take none names all thirteen: the twelve the code refused, and ting.
  - SPEC-engines, the files cctao hands ast-grep: a new sub-bullet says which files are the rule's language,
    including documents that take every file.
  - SPEC-baseline, the failed listing bullet: the why of a failed base copy puts the copy's folder in front of the
    `Repo` port's error.
  - SPEC-baseline, Which outcome wins: outside any repository with git absent, a rule that needs the listing is not
    available with the why `git not found on PATH`.

## What changes
- **Config support is declared, not listed.** ADR 0007 refused a `config` on an engine that takes none. The engines
  that take none were a hand list (`crates/engines/src/internal/refused.rs:10-26`), and the spec named eight of the
  twelve it held. An engine added without updating the list accepted a `config` and ignored it (finding
  ozplnqlzoxnuqqlyyvvoxyuzwqwyxxkr#26). One already did: ting (`Engine::Tessera`) has no config argument, so
  `entry/entry_cmd.rs:17-18` dropped a rule's `config` unseen. Orc-Tao's order engines-config-declared (#17336, #17345,
  #17354) builds the field and refuses it for all thirteen.
- **ast-grep's selection is broad where cctao cannot tell.** A rule YAML document with no `language`, a language
  ast-grep does not list, or text that does not parse takes every file (`ast_grep/ast_grep_keeps.rs:42`; finding
  ozplnqlzoxnuqqlyyvvoxyuzwqwyxxkr#12).
- **Missing git outside a repository is not available.** Outside any repository with git absent, a rule that is not
  git's own gives `git not found on PATH` (`vale/run_vale.rs:18`, `internal/run_rules_counted_with.rs:34`; finding
  xvrosnlmwqynzlrvuyrmzwnlvkrqwnpq#1). The spec spoke only of a folder inside a repository.
- **The base copy's why names the copy.** A failed copy is Failed with `cannot make the base copy <folder>: <the Repo
  port's error>` (`internal/make_base_copy.rs:14`; finding xvrosnlmwqynzlrvuyrmzwnlvkrqwnpq#2).

## Why
- **An omission must not silently ignore a setting.** With a field each entry must fill, a new engine cannot be
  added without answering, and the refusal holds for it from its first day.
- **The three diagnostics keep the outcome and the cause accurate.** ast-grep reports only real matches, and nothing
  is silenced. A rule with git absent is never reported clean, and it gets the not-available exit. A failed base copy
  keeps the port's reason and adds its folder. Each was a question about spec wording, not a weakness (tao 4
  verdict, the four open severity 3 findings), so the spec now says what the code does.

## Not chosen
- **Skipping a document with no `language`, as an empty one is skipped.** That would read a rule as covering nothing
  where ast-grep might have checked files.
- **A reason naming the engine instead of git** for the missing-git case. The cause is git, and the outcome is
  already not available.
