# 0142. `--loosened` with no base rule file has no override

- Date: 2026-12-27
- Decided by: Bob, through creator #18009 (2026-12-27), answering question tao-rule-overrides-6, which ADR 0141 left
  open: "missing base rules means no comparison is possible. Keep exit 2 with explicit missing input and no
  fabricated result." The designer wrote the spec text while Bob was away.
- Spec change: SPEC-cli, "Each refusal cctao imposes has its own override". The sentence naming what is not a
  refusal gains `cctao rules --loosened` against a base with no rule file.

## What changes
- **Nothing in what cctao does.** `--loosened` already stops with exit 2 and `no rule file <name> at base '<rev>'`
  (SPEC-cli, Approvals under `--base`). The overrides section now says that this is not a refusal, so it gets no
  setting.

## Why
- **There is nothing to override.** With no rule file at the base, the base has no rules to compare. No setting can
  bring them into being, and any answer given anyway would be made up.

## Not chosen
- **Reading the missing base file as an empty one,** as `check --base` does for approvals. Against an empty
  base, nothing today could read as loosened, so `--loosened` would give a clean answer made up from a file that is
  not there.

## Unchanged
- ADR 0141's other text. Creator #18009 also keeps Bob's override requirement where an independent, trusted,
  absolute user config exists, and asks for no new config discovery. ADR 0141 already reads one fixed file,
  `~/.config/cctao/config.toml`, only from an absolute home and outside the repository being checked.
