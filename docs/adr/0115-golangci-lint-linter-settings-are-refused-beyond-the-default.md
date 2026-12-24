# 0115. golangci-lint's linter settings are refused beyond the default

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' seven picks (#15357, engines-tao4-silencers part A,
  asked for by its reviewers). Picks 2 to 7 are taken. Pick 1 is taken with one change: a written value equal to the
  linter's default is not refused.
- Spec change: SPEC-engines-common, "No silencer is honoured unseen", the golangci-lint bullet. It names the
  `linters.settings.<linter>` family and draws the line for refusing its keys. The keys themselves are listed in
  ENGINES.md.

## What changes
- Part A classified every key under `linters.settings.<linter>` that can leave out files or findings, 62 linters in
  all, from the config schema embedded in golangci-lint 2.16.0. No run flag reaches those settings, and
  `--no-config` is ruled out, so the keys are refused (ADR 0107, treatment 2).
- The spec named only golangci-lint's top-level keys, so the reviewers asked where the line runs. It now runs here:
  - **The default is the line.** A written value is refused when it leaves out what the default reports. A
    default that already leaves something out (`errorf-multi`, nilnil's `only-two`, errcheck's
    `disable-default-exclusions`, nolintlint's `allow-unused`) is the check as the linter defines it, stated in
    ENGINES.md. The same holds for RuboCop, whose cop `Exclude`s are refused only beyond rubocop's stock list.
  - **Enums and levels** (gosec's confidence and severity, godot's scope, godoclint's and wsl_v5's default,
    misspell's mode, revive's confidence) are refused only at the values that leave findings out, not at every value.
  - **Selection lists:** a list that replaces the default set is refused; one that only adds is not (govet's
    `enable`). gosec's `config` is refused only for its exclude-like keys.
  - **Policies** (depguard's rules, gomodguard's allowed modules) define what the check reports, and are not
    silencers.
  - **The schema's description decides** what a key does, not its name (nolintlint's `allow-unused`).

## Why
- **Over-refusing is a defect.** A rule refused for a value that leaves nothing out costs the user a rule and gains
  the exception count nothing.
- **A written default changes nothing.** Refusing it would only make the user delete a line that has no effect.
- **The rule file holds exceptions, not the engine's definition of a check.** A policy list or a linter's own default
  is what the check is; a value that leaves out what that check would report is an exception, and belongs in the rule
  file.

## Not chosen
- **Refusing every written silencing value, the default included (pick 1 as sent).** It refuses a line with no
  effect, against pick 2's own rule.
- **Refusing every value of an enum or level setting (the code as it was).** That refuses defaults.
- **Naming every key in the spec.** The keys change with golangci-lint's versions; the spec gives the line, and
  ENGINES.md lists the keys for the tested version.
