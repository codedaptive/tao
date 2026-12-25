# 0125. A SwiftLint alias in a nested config is stated

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's question #16179 (zqosmwou#2, severity 3, security). The
  engines preflight is `workcrews/engines/ledger/notes/engines-sev3-swiftlint/preflight.md`. Orc's pick (a) is
  taken.
- Spec change: SPEC-engines-common, "No silencer is honoured unseen":
  - the Stated case (3) also covers a setting cctao reads but cannot tie to the rule;
  - the SwiftLint bullet says a nested `disabled_rules` naming the check by its identifier is refused, and one naming
    it by an alias is stated.

## What changes
- **The gap.** A `.swiftlint.yml` in a subfolder can turn off the check in `disabled_rules`. cctao refuses that when
  the entry is the check's identifier (`nested_off_why.rs:46`). SwiftLint also accepts other names for some rules,
  such as an older identifier of a renamed rule. An entry written that way silences the rule, and cctao does not see
  it.
- **Neither of the first two treatments can be built:**
  - *Turned off.* The one switch is `--config`, which drops the whole subfolder file, including settings that are
    not silencers, such as a nested threshold for the check. That changes what the check reports. The spec already
    refuses to do this for RuboCop.
  - *Refused.* That needs the list of names SwiftLint accepts. The repository holds none (`swiftlint_entry.rs:46` is
    `no_alias`), and refusing every nested entry would refuse rules the setting does not touch.
- **So it is stated (3).** ENGINES.md names the gap. The Stated case is widened to cover a setting cctao reads but
  cannot tie to the rule. The `.gitattributes` limit (ADR 0109) is already stated for a similar reason: cctao sees
  the file but has no way to act on it.

## Why
- Each limit is written down, not silent. The exact-name refusal stays, and it catches the usual spelling.

## Not chosen
- **Dropping nested configs with `--config` for the check** (option b): it changes findings for settings that are not
  silencers.
- **Refusing every nested `disabled_rules` entry** (option c): it refuses rules the setting does not touch.
- **Reading the names from `swiftlint rules` at run time** (option d): a new program run in the pipeline, which is a
  feature. It goes to the next review.
