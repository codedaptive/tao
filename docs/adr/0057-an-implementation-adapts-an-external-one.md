# 0057. An implementation may depend on the external implementation it adapts

- Date: 2026-12-17
- Decided by: the designer while Bob was away. It takes Coord-procio's pick from wave 1 (#8586).
- Spec change: SPEC-layers, "An implementation and its interfaces". An implementation never depends on another
  workspace implementation, but it may depend on the external implementation it adapts (repo-git on ccvcslib). In
  the layer check, an implementation's dependency on ccvcslib is allowed. Logic's dependency on ccvcslib is still a
  breach.

## Why
- ccvcslib counts as an implementation so that logic reaching git directly shows up as a breach (engines and report
  today, on the allowlist). Without this sentence the same rule also refused repo-git, whose whole job is to put
  ccvcslib behind `Repo`, and the allowlist takes no new row.
- Implementations are kept apart so that each one sits behind an interface and is joined only by the program. An
  adapter's dependency on the external library it wraps is not two implementations reaching each other: it is the
  adapter itself.
- The layer check's judge in cli has to allow an `implementation` to depend on ccvcslib, so that repo-git passes
  when it lands.
