# 0144. The home folder's link refusals get their settings

- Date: 2026-12-27
- Decided by: Bob's per-refusal override requirement (ADR 0141; creator #15253, #17149, #17976). Orc-Tao ranked the
  existing refusals by reach (#18076) and put the home folder's links first, with the parts every setting shares.
  The designer chose the settings and wrote the text.
- Spec change:
  - SPEC-cli, the overrides section: the settings so far, and how cli reads the user's config's table.
  - SPEC-cli, WO-cli-5: `records_through_links`.
  - SPEC-cli, WO-cli-state: `config_through_link`, and `cctao state`'s `overrides:` line and JSON key.
  - SPEC-cli, WO-cli-4: `install_record_through_links`.
  - SPEC-report, WO-report-1: `overrides_in_force`.
  - SPEC-rules, WO-rules-2: the rule file's `[refusal_overrides]` and its Problems.

## What changes
- **Three settings, all in the user's config.** cctao refuses a symbolic link, or on Windows a reparse point of any
  tag, under the home folder in three places, and each gets its own setting:
  - `records_through_links`: `cctao check` writes the savings log, telemetry and session keys through a link.
    Without it, a check records nothing there and says nothing.
  - `install_record_through_links`: install and uninstall keep the record in a state folder reached through a link.
    Without it, they stop with exit 1.
  - `config_through_link`: `cctao state off|on` writes a linked config in place. Without it, they stop with exit 2.
  Each still refuses what is not a folder or a regular file, and still compares identities where it did before, on
  the file or folder the link reaches.
- **The parts every setting shares.**
  - cli reads the user's config's table, but only when it is trusted (ADR 0141), and names a bad key on stderr.
  - The report lists every setting in force under `overrides_in_force`, apart from the exceptions.
  - `cctao state` shows the user's config's settings.
  - The rule file's `[refusal_overrides]` is read by rules, and a home setting there is a Problem.

## Why
- **These refusals reach every run.** Every check writes under `~/.local/state/cctao`, in every repository. So a
  home folder kept in links (a dotfile manager) or synced by OneDrive records nothing today, and the user has no way
  to say that this is intended.
- **One setting each.** The three refusals guard different things and stop different commands, so one setting for
  all three would be the blanket bypass Bob ruled out.
- **The why shows where a person looks.** A check's refusal is silent by design (WO-cli-5), so `cctao state` carries
  the setting's name beside the refused file.
- **The table is named apart from `[[override]]`** (Orc-Tao #17989), since a one-letter slip between the two would
  give a confusing error.

## Not chosen
- **A setting per file** (savings log, telemetry, session keys). They are one recording, written through one path
  (`append_under_home`), and turned off together by `cctao state off`.
- **Settings in the rule file** for any of the three. A repository must not loosen the guards on the user's home
  (ADR 0141).

## Unchanged
- The rest of Orc-Tao's ranked list gets its settings as each order is cut. A `--rules` path that is not a regular
  file is not a refusal (a rule file cctao cannot read; ADR 0141). The refusals of exceptions kept outside the rule
  file (ADR 0107) are refusals, and they come last on the list for their risk, not because they are exempt.
