# 0030. The tokens-saved line is off by default, always recorded, and summed by `cctao stats`

- Date: 2026-12-10
- Decided by: Bob, 2026-12-10, through creator #6519, #6521, #6523 and #6525. Bob: "Off by default"; "Remove every
  instruction to the agent ... the line is a plain output string"; "the report is part of the tool's stats command
  ('<tool> stats', with --since and --json; create it where the tool has none)"; "the tool always records the
  tokens-saved estimate for every call, on or off"; "the toggle ... controls only whether the savings line is printed
  in the output"; "estimates labelled as estimates"; and "CODETEAM_SESSION is an internal name in public output; give
  it a public name (CCTAO_SESSION or a setting) and keep the old one working". Details are the designer's.
- Spec change: SPEC-savings (The line, The switch, The log, The help, the skill text, Once per session, new section
  cctao stats), SPEC-cli (the session variable, the `stats` command), SPEC-moot (the session field).
  - The line drops the ask and the 🌱 sign-off.
  - Off by default. `CCTAO_TOKENS_SAVED=1|0`, then `savings_line` in the config, then a session turns it on.
  - The session is `CCTAO_SESSION`, else `CODETEAM_SESSION`.
  - The log gains a line for every check with K ≥ 1, session or not (`"session":null` without one). With no session
    every run counts; once per session holds only within a session.
  - `cctao stats [--since] [--json]` sums the log per repository and in total, labelled as estimates.

## Why
- Four blind reviewers in two rounds called the "tell the user" text a dealbreaker: a tool must not instruct the agent
  that reads its output.
- A user who wants the figure asks `cctao stats` for it; the line is for those who switch it on.
- Recording off (`state = false`) still stops the log. It is the user's switch for everything cctao keeps (ADR 0013),
  a separate setting from the line's toggle, which is the one Bob said never stops the recording.

## Not chosen
- A separate `cctao saved` verb: Bob put the report in `stats`.
- Counting nothing without a session (the old rule): every call is recorded now, so `stats` works for anyone.
