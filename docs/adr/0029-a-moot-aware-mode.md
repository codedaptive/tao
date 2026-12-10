# 0029. A MOOT-aware mode: each check files the rules it found broken in MOOT

- Date: 2026-12-10
- Decided by: Bob, 2026-12-10, through creator #6487: "all the tools should become moot aware mode that can log
  agentic trends and states into moot". The design is the designer's.
- Spec change: new `SPEC-moot.md`. Off by default; on by `moot = true` in `~/.config/cctao/config.toml` or
  `CCTAO_MOOT=1`, off by `CCTAO_MOOT=0` or recording off. Each `cctao check` that prints a report files one
  `structured_json` memory through `mootx01 query file_memory`: the rules broken with their counts, the silenced, the
  not available, failed and covers-nothing rules, exceptions in force and expired, exit and base mode. No message,
  path, line or code text. Bounded at 5 seconds, silent on any failure; the output and exit code never change.
  `cctao state` shows the mode.

## Why
- What Tao sees that a team would want to learn from over time is which rules its agents keep breaking, and which
  are silenced, missing or failing. One memory per run lets MOOT find the trend; cctao stays a checker.
- MOOT's own CLI, not a link: cctao runs engines as programs and links none, and MOOT is one more program. Called only
  when the mode is on and `mootx01` is on PATH, so cctao stays useful alone and its daily work never waits on MOOT.
- Counts and ids only: a finding's text and place stay in the local telemetry file, never sent anywhere.
