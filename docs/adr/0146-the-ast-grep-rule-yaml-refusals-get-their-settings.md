# 0146. The ast-grep rule YAML refusals get their settings

- Date: 2026-12-27
- Decided by: Bob's per-refusal override requirement (ADR 0141; creator #17976 placed this family in the rule file).
  Orc-Tao ranked it second (#18076) and asked for the settings (#18341). The designer chose the settings and wrote
  the text while Bob was away.
- Spec change:
  - SPEC-engines, ast-grep check path: the three settings.
  - SPEC-rules, WO-rules-2: `[refusal_overrides]` takes the three keys, and `rules::RuleSetting` names them.
  - SPEC-cli, the overrides section: the settings so far, and the reads that follow no link but are not refusals.
  - SPEC-engines-common, Links in what cctao reads: a Failed read names its setting.

## What changes
- **Three settings, all in the rule file.** cctao reads an ast-grep rule's YAML for itself (ADR 0098, ADR 0108). Three
  of the ways that read can fail the rule are guards, and each gets its own setting:
  - `ast_grep_rule_outside_folder`: a `check` path outside the rule file's folder is read where it points.
  - `ast_grep_rule_through_links`: the YAML is opened following the links on its path.
  - `ast_grep_rule_hard_linked`: a YAML with more than one hard link is read.
- Each one lifts only its own guard. A link that leads outside the folder needs both the link setting and the
  outside setting.
- The other ways the read fails are not guards, so they get no setting: a YAML that is not a regular file, a part
  changed while it is opened, a folder that cannot be opened, and a file that cannot be read.

## Why
- **They guard the repository's own check.** A rule YAML only shapes what one rule looks for, so the repository
  decides (ADR 0141, the rule file). None of them guards the user's home.
- **One setting each.** A shared rules folder kept outside the repository, a rules folder kept as a link, and a YAML
  hard-linked between two repositories are different set-ups. One setting for all three would be the blanket bypass
  Bob ruled out.

## Not chosen
- **Settings for the other reads that follow no link.** These are not refusals as SPEC-cli defines one: no rule
  fails, no command stops and no file is left unwritten.
  - ShellCheck leaves out a link, but its target is listed itself when it is in scope.
  - The git engine skips a path that is not a regular file, as git itself does.
  - A finding's key reads a link as empty text on both sides, so the keys still meet (ADR 0064, ADR 0080).
- **ast-grep's sgconfig.** Its refusal guards code a repository could load. It is item 4 on Orc's list, row 2 of the
  families, and gets its setting when that order is cut.
