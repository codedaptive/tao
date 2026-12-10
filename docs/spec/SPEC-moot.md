# SPEC moot: the MOOT-aware mode (2026-12-10)

Governed by: Bob, 2026-12-10, through creator #6487: "all the tools should become moot aware mode that can log
agentic trends and states into moot" (ADR 0029). Owner: cli (the binary is the only crate that knows a run is over);
procio runs the program. Queued for when Tao runs again; built after the documentation pass.

## What it is
Code Chi keeps each run honest; MOOT (https://mootx01.ai) remembers across runs. With the mode on, each `cctao check`
files one memory in MOOT saying which rules this run found broken, so a team can learn over time which rules its
agents keep breaking. cctao never reads MOOT back: the trend is MOOT's to find, not cctao's.

## Off by default; two switches
- `moot = true` in `~/.config/cctao/config.toml`, the file that holds `savings_line` and `state` (SPEC-savings, The off
  switch). Default false. A non-bool `moot` is a bad config as any other key is: one stderr line, the defaults.
- `CCTAO_MOOT=1` in the environment turns it on for that run; `CCTAO_MOOT=0` turns it off whatever the config says.
  Any other value is ignored.
- Recording off (`state = false`, SPEC-cli WO-cli-state) turns it off too: `cctao state off` means cctao keeps and
  sends nothing.
- `cctao state` gains one line after `recording:`: `moot: on|off (<why>)`, the why naming the switch that decided it,
  and, when on, `mootx01 found` or `mootx01 not on PATH`. `--json` gains `"moot": {"on", "why", "found"}`.

## What is sent
One memory per `cctao check` that prints a report (not at exit 2), after the report is written and the exit code
chosen. Its content is one JSON object (`kind` `structured_json`), format 1:
`{"format":1,"tool":"cctao","version","time","repository":"<root id>","folder":"<rule file's folder, absolute>",
"base_mode","kind","exit","broken":[{"rule","engine","severity","kind","findings":<n>,"new":<n|null>}],
"silenced":[{"rule","by":"exception|suppression","count"}],"not_available":["<rule>"],"failed":["<rule>"],
"covers_nothing":["<rule>"],"exceptions_in_force":<n>,"expired":<n>,"session":"<session (SPEC-savings, Once per session) or null>"}`.
- `repository` is the telemetry root id (SPEC-cli WO-cli-5); `new` is the count under `--base`, null without.
- **Never sent:** a finding's message, path, line or code text; a secret; the rule file's text. Counts and rule ids
  only. A watch rule is left out, as it is from every output (SPEC-report WO-report-5).
- Subject `cctao check <repository root id>`, location `tools/cctao/<root id>`, sensitivity `normal`, exportability
  `private`.
- A run with nothing broken, silenced or unavailable is still sent: a clean run is part of the trend.

## How it reaches MOOT
- Through MOOT's own CLI: `mootx01 query file_memory --json --content <json> --subject <subject> --location
  <location> --kind structured_json --sensitivity normal --exportability private`, found on PATH as procio finds any
  program, run through `procio::run` with a timeout of 5 seconds. cctao calls it only when the mode is on and
  `mootx01` is on PATH. It talks to the local daemon only; nothing reaches the network.
- Any failure (not on PATH, a non-zero exit, a timeout, output that is not a filed memory) is silent: no line, no
  retry, no queue. The output and the exit code of `cctao check` never change, mode on or off.
- One call per run. With no session the mode works the same; it needs no session variable.

## Unchanged without MOOT
With the mode off, or MOOT absent, cctao runs exactly as before: no program is looked for, no time is spent, nothing
is said. `cctao check` never waits on MOOT beyond the 5-second bound.

## Help and docs
`cctao help` names the switch in one line. README, AI_START_HERE and llms.txt carry the MOOT section (creator #6487
(1)); OUTPUT.md gives the memory's format.

## Tests (rule 11; none needs MOOT running)
- ZUT: the memory's JSON from a given report and run fields (broken, silenced, new under a base, watch rule left out,
  no message or path in it); the switch's answer from config, `CCTAO_MOOT` and `state` in every combination; the
  `mootx01` argument list.
- ZIT, in process with a fake runner seam: mode on and found calls the runner once with that argument list; mode off,
  or not found, calls nothing; a runner that fails or times out changes neither the output nor the exit code.
- ZIT, the built binary: a stub `mootx01` script the test puts first on PATH (HOME a temporary folder) records its
  arguments; mode on gives one call per check, mode off none, `state off` none, exit 2 none.
