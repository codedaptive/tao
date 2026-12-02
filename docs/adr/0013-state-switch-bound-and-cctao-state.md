# 0013. What cctao keeps: one off switch, a bound with rotation, and `cctao state`

- Date: 2026-12-02
- Decided by: the designer, on Bob's order through creator #5012 (2026-12-02, REQUIRED, from a blind outside review
  of Tao): "The local savings/telemetry file: an obvious off switch, a size bound with rotation, and 'cctao state'
  showing where it lives and what it holds." Bob's rule for the review: "bring the code up to the promises; never
  weaken the promise to fit the code." Spec lines and ADRs with no question to Bob; Bob is away, and this is written
  for his review on his return.
- Spec change:
  - `SPEC-cli.md`: WO-cli-state, new. It lists what cctao keeps, adds the switch `state` and the commands `cctao state
    off` and `on`, sets the bound (16 MiB per log, one older file, keys files dropped after 30 days unchanged), and
    adds `cctao state` with its text and JSON. The header, WO-cli-1's command list and WO-cli-5 (when, never read
    while working, limits) follow.
  - `SPEC-savings.md`: the config file holds `state` too and `cctao state` writes it; the log's bound; the help names
    `cctao state`.
  - `SPEC-engines.md`: the base run's cost sentence, corrected (Kong's finding on the ADR 0011 squash): the change
    rules never run on the base, and ENGINES.md gains the cost with the reference update.

## Why
- **One switch for everything a check records.** The savings log, the telemetry files and the session keys are all
  written by `cctao check` in one folder. Three switches would make "off" a puzzle. The key sits in the config file
  cctao already reads (`savings_line`), so there is one place to look.
- **A command sets it, so it is obvious.** A person who finds cctao writing under their home should stop it with one
  command, not by learning a TOML key. `cctao state` names the command on its second line. The rule that "nothing in
  cctao writes this file" gives way for that one key. The rest of the file is kept as written.
- **Off writes and reads nothing.** Off means the state folder is left alone. Without the keys a run cannot be counted
  once per session, so nothing is counted, as with no session. A count that repeated would break SPEC-savings'
  promise. The findings and the exit code never depend on the switch.
- **16 MiB, one older file.** A telemetry line with many findings can be kilobytes, so the bound must hold thousands
  of runs. One older file keeps the recent past and caps each log at 32 MiB. Rotation by rename is the plain form
  every log tool uses, and it needs no lock. A rare race between two runs can lose one older file; that is stated.
- **Keys files expire after 30 days unchanged.** One file per codeteam session grows a folder without end. A session
  idle for 30 days that comes back counts its runs again, which errs toward counting, as the store already does.
- **`cctao state` shows the shape, never the findings.** It names each file, its size, its lines and its last
  time, and says in words what each line records. The charter keeps telemetry out of what an agent reads while
  working, so `cctao check` still never reads it. `cctao state` is the command a person runs to see what cctao
  keeps, which is what Bob asked for.
- **The install record is not recording.** install and uninstall need it to remove exactly what they placed. It is
  written only when a person runs them, so the switch leaves it.

## Not chosen
- **An environment variable as the switch.** It holds for one shell, not for the person. It can be added later
  if CI asks.
- **A setting for the bound.** Bob asked for a bound, not a knob. A fixed bound keeps the docs and tests simple.
- **`cctao state clear`.** Not asked. The folder is named, so a person can remove it. Held for Bob's next review.
- **Reading the logs into `cctao state`'s output.** It would show findings outside the working flow the charter keeps
  them out of.
