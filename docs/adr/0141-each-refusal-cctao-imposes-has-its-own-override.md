# 0141. Each refusal cctao imposes has its own override

- Date: 2026-12-27
- Decided by: Bob, 2026-12-24, through creator #15253 (relayed by Director-Tao #15254): "every Code Chi tool-imposed
  rule that blocks an action needs a configuration override specific to that rule, with defaults unchanged ...
  document each default, setting, scope and effect, name the setting in refusal output, require tests in both modes
  and flag existing hardcoded blockers for prioritization; no blanket bypass or new milestone". Creator #17149:
  "keep defaults, name the relevant setting, test both modes and distinguish overrides from exceptions". Where a
  setting is set, creator #17976 for Bob (question tao-rule-overrides-5, point 1): "Separate overrides in trusted
  user configuration outside the governed repository. Preserve defaults without a trusted absolute location. A
  relative HOME cannot authorize itself." The designer wrote the spec text while Bob was away.
- Spec change: SPEC-cli, a new section after WO-cli-2's output rules, "Each refusal cctao imposes has its own
  override".

## What changes
- **The rule is in the spec.** It defines a refusal, and says each one has one setting of its own, defaults
  unchanged. Each refusal's line documents its default, setting, place and effect. Its why names the setting, and
  the report lists the overrides in force apart from the exceptions. Each refusal is tested in both modes.
- **Where a setting is set.**
  - A repository's refusals: in its rule file, under `[refusal_overrides]`. That name keeps it apart from the
    existing `[[override]]` tables, which change a set's rule (Orc-Tao #17989).
  - Refusals that guard the user's home: only in the user's own `~/.config/cctao/config.toml`, the file that already
    holds `state` and `savings_line`. That file counts only when the home folder is absolute and the file lies outside
    the repository being checked. Otherwise every default holds, and cctao says the overrides were not applied.
- **A home folder that is not absolute has no override** for the refusals SPEC-platforms gives it, including the two
  that ADR 0140 added for `cctao check`, `cctao stats` and `cctao state`. Those were left open in ADR 0140.
- **Nothing is built by this ADR alone.** Each refusal gains its setting when it is built or next changed. Orc-Tao
  orders the existing refusals by priority.

## Why
- **A repository must not switch off what protects the user from it.** A rule file is the repository's own text. A
  guard on the user's home folder is set where only the user writes.
- **A relative home is not a place.** It is resolved against whatever folder cctao runs in, a checkout included, so
  a config found through it could be the repository's own file.
- **A config inside the checked repository is the repository's text,** wherever the home variable points.

## Not chosen
- **Every setting in the rule file.** The repository could then turn off the guards on the user's home.
- **Every setting in the user's config.** A repository's own refusals belong with the rule file that the repository
  reviews, beside its exceptions.
- **A setting for the relative-home refusals in an environment variable.** It would be a second way to authorize
  them, from the same environment that set the relative home.

## Open
- **`cctao rules --loosened` with no base rule file.** Question tao-rule-overrides-6. If Bob does not answer, it
  stays an error in what was asked, exit 2, with no override.
