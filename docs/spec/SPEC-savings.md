# SPEC savings: tokens saved (2026-11-20)

Governs the tokens-saved count of `cctao check`: the numbers, the line, the JSON `saved` object, the off switch,
the log and the once-per-session count. Milestone M5. Reference: graft 0.16's grep answers (text first line; JSON
`saved` object). Two lanes: engines counts what each engine run printed, and cli does the rest. report, rules and
procio do not change. HOME, `$HOME` and `~` below are the home folder of SPEC-platforms: HOME on macOS and Linux,
USERPROFILE on Windows.

## The numbers
- **Characters** are Unicode scalar values of the text as cctao holds it (output read lossily as UTF-8), not bytes.
- **Tokens** = characters / 4, **rounded half up**, as graft does (2,161,007 chars is 540,252 tok, not 540,251).
- **K** = the engine check runs `cctao check` made: one per rule whose engine ran (findings, clean or Failed after it
  ran). A NotAvailable rule ran nothing. A watch rule's run is not counted (Tao step 4.2, SPEC-rules WO-rules-9):
  its output reaches no one, so reading it raw was never the cost cctao saves. Nor is a run whose output no agent
  would read in cctao's place, for the same reason: counting it would inflate the savings. These are the git
  entry's checks, whose counts come from git's own listings rather than from a diff anyone would read, and the
  layer engines `cargo-metadata` and `swift-package`, whose JSON answers no agent reads (SPEC-scripted-checks),
  and `ripgrep`, whose `--json` records no agent reads either: an agent's own rg prints far less, so counting
  them would inflate the savings (SPEC-text-and-change-rules).
  Nor are the runs on the base under `--base` (SPEC-engines WO-engines-base-run; milestone tao 10, ADR 0011): an
  agent without cctao runs its linters once, on its own tree, so only the head's runs are the cost cctao saves. They
  write no once-per-session key.
- **Baseline B** = the tokens of the stdout plus stderr of those K runs. Clippy's set-up helpers (lint list,
  locate-workspace) and any version or availability probe are not counted.
- **B counts what the engine limited to the rules would print** (Bob, 2026-12-11, through creator #7701: "tokens
  saved are measured against the same engines limited to the same rules the agent would have run (and a shared
  engine run counted once), not their raw default output"; ADR 0040; built after the stop lifts). Of each counted
  run:
  - **an engine cctao limits by its own flag** to the run's rules' checks (ruff `--select`, SwiftLint
    `--only-rule`, an ast-grep rule file, and the like): all of its stdout and stderr, as above;
  - **an engine that runs more than the rules check,** where cctao picks the answers out of its output
    (markdownlint; clippy, whose `--warn` adds the rule's lint to clippy's default lints): only the records of the
    output that answer one of the run's rules, each record (a
    JSON object, or a line of a line format) counted whole, plus the run's stderr. A record no rule of the run
    reads is not counted. The records are read from the stream the engine prints its report on: an engine that
    prints it on stderr (stylelint) has its stderr report counted by record the same way, and only its stderr text
    outside the report counted whole. Counting stops at the first record cctao cannot read: it and every record
    after it count 0, since a record no rule can read answers none, and what follows it cannot be told apart.
    Records are read by the engine's own parser, so output that parser rejects as a whole (an unparsable document,
    an exit code or build status it does not accept) answers no rule and counts 0. A shared run has one output and
    one acceptance: when any of its checks is rejected, the run's answered part counts 0. Where the parser rejects
    the whole output for an unreadable record (mypy's or clippy's stream with a line that is not JSON), the whole
    output rule wins: every record counts 0, including those before it. The stop at the first unreadable record
    applies only where the parser reads the records before it.
    Undercounting B lowers the savings; it never inflates them.
  - The engines lead lists in ENGINES.md, per engine, which of the two its runs are.
  - A shared run is still one counted run (SPEC-engines-common, WO-engines-shared-runs). So an engine whose
    output matches the agent's own limited run gives a figure near 0, and N never goes below 0.
  - "The raw output" in the line, the help and `cctao stats` names B as counted here: what the engine runs print,
    limited to the rules. The words stay as they are (ADR 0048).
- **Output X** = the tokens of cctao's own answer: in text, everything on stdout after the line; in JSON, the object as
  printed with `saved` left out.
- **Saved N** = B − X, never below 0. **P** = N × 100 / B, rounded down; 0 when B is 0.
- Numbers in the line carry thousands commas (`526,660`); in JSON they are plain integers.

## WO-engines-savings
- Per rule, not one total: `run_rules`, or an additive call (shape is the lane's; e.g. `RuleRun { rule, engine,
  outcome, raw_chars }`), gives each rule's engine and the character count of its counted run as
  `raw_chars: Option<usize>`: None when there was no counted run (its engine did not run), Some(0) for a run that
  printed nothing (as built). K is the number of Some; B is the tokens of their sum. The count is
  taken where the adapter reads the run (the parse step), so a helper or probe never adds. `RuleOutcome` does not
  change.
- Tests (rule 11): ZUT with a fake `Host` per adapter: the count is the fake stdout + stderr characters of the
  check run, a helper's output is not counted, NotAvailable is None, a run that printed nothing is Some(0),
  non-ASCII output counts characters. For an engine that runs more than its rules check (ADR 0040): a record that
  answers no rule of the run is not counted.

## WO-cli-savings
- **The line.** First line of `cctao check`'s text stdout when K ≥ 1 and the line is on (The switch, below), exactly:
  `[cctao] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K engine run(s) ≈ B tok (estimate)`
  It is a plain output string and asks the agent for nothing: no instruction to tell the user, no sign-off (Bob,
  2026-12-10). No line when the line is off, when K is 0, at exit 2 (usage error, rule-file problems),
  under `--json`, or on any command other than `check`.
- **JSON.** `cctao check --json` carries `saved` on every report, whatever the switch:
  `{"counted": [{"rule": "<id>", "engine": "<engine>", "chars": <n>}, ...], "engine_runs": K, "baseline_chars": ..,
  "output_chars": .., "baseline_tokens": B, "output_tokens": X, "tokens_saved": N, "percent": P}`; `counted` holds
  the rules this check ran (after `--kind`) other than watch rules, in rule-file order, `chars` 0 where its engine
  did not run, and `baseline_chars` is their sum. A watch rule is left out of `counted` too (cli
  watch-savings), so K, B, `counted`, the line and the log agree: a check whose only runs are watch rules'
  prints no line and writes no log line. A shared run counts on its first settled rule that is not watch
  (SPEC-engines-common, WO-engines-shared-runs). The text line never appears in JSON
  output (codeteam-jj's tool-check reads stdout as one JSON object).
- **The switch** (Bob, 2026-12-10: "Off by default"; "The on/off setting only decides whether the savings
  line is printed in the output; it never stops the recording"). The line is off by default. The first that applies
  decides: `CCTAO_TOKENS_SAVED=1` turns it on and `CCTAO_TOKENS_SAVED=0` off (any other value is ignored); then
  `savings_line = true` or `false` in the selected user file (SPEC-cli, Home config); then `CODETEAM_SESSION` set,
  not empty and plain (Once per session) turns it on, so codeteam's teams see no change; else off. `CCTAO_SESSION` names the
  session and never turns the line on, so a user who sets it still has the line off by default. It
  decides the line alone; `saved`, the log and `cctao stats` are the same either way. No home or neither file means
  the default. An unreadable file, bad TOML or an unknown top-level key gives one stderr line,
  `cctao: ignoring <file>: <why>`, and the default. Name the selected file (`~/.code-chi/cctao.toml` or
  `~/.config/cctao/config.toml`), not the other candidate. The warning never changes the exit code. Since
  milestone tao 10 (ADR 0013) the file also holds `state`, the switch for everything `cctao check` records. The
  config is read, and a bad file reported, on every check that would record (a home folder set, a report printed),
  whatever K is, since telemetry is written with K = 0 too (SPEC-cli WO-cli-state). That is the same in text and
  under `--json`: stderr never touches the JSON on stdout. `cctao state off` and `cctao state on` write the file,
  keeping every other key. Only `cctao config relocate` moves it, without changing its contents.
- **The log.** Each `cctao check` report with K ≥ 1 (so none at exit 2, as for the line), text or JSON,
  whatever the line's switch says, with or without a session, unless recording is off (`state = false`, the user's
  switch for everything cctao keeps, SPEC-cli WO-cli-state), appends one line to
  `~/.local/state/cctao/savings.jsonl` (folder made if missing):
  `{"time":"<UTC RFC 3339, seconds>","folder":"<rule file's folder, absolute>","verb":"check","output_tokens":X,"baseline_tokens":B,"session":"<session>"}`, where `<session>` is the session's name, or `null` with none. The deck totals only lines with a non-empty session (tao 8), so lines with `null` leave its totals unchanged.
  One write per line on a file opened for append. A write failure is silent and changes nothing; a symlink at the
  log's path is never written through: no write, silent (cli-savings-log-link). On Windows any reparse point counts
  as a symlink (SPEC-cli WO-cli-5, "A link on Windows is any reparse point"). No HOME: no log.
  `cctao uninstall` leaves it. The checks live in cli's `home_files/append_under_home`, shared with the telemetry file
  (SPEC-cli WO-cli-5); the error a refused path gives, never shown, reads `<path> is not where cctao
  writes under HOME`. With `state = false` no line is written, and the session keys below are neither read nor
  written, so nothing is counted (SPEC-cli WO-cli-state). The log is bounded at 16 MiB with one older file,
  `savings.jsonl.1`; a keys file past 16 MiB starts anew, and keys files unchanged for 30 days are removed (SPEC-cli
  WO-cli-state, The bound).
- **The help.** `cctao help` gains a short paragraph: each check estimates the tokens saved against the raw output
  of the engines it ran, at characters / 4, an upper bound against reading that output whole; the line is off by
  default and `CCTAO_TOKENS_SAVED=1` or `savings_line = true` in the selected home config prints it; the JSON
  `saved` is always there; each such check appends to `~/.local/state/cctao/savings.jsonl`, and `cctao stats` sums
  it; `cctao state` shows what cctao keeps, and `cctao state off` stops it.
- **The installed skill text** (`skill_text`) names the line as an estimate that appears only when switched on, and
  `cctao stats`. It asks the agent to report nothing.
- Tests (rule 11): ZUT through the `CheckWorld` seam with fake counts: the exact line, rounding, the floor at 0, P
  with B 0, no line at K 0 or exit 2 or under `--json`, the JSON object, the switch off, a bad config (one stderr
  line, default, same exit). The log under a HOME the test made. Validation (make accept), Orc's measure: on a
  throwaway repository, `saved` equals the hand count exactly and the line's N and P match it; the switch drops the
  line; the log gains one line per run. HOME always points at a folder the test made.

## After both land (orc; the designer drafts)
- README and OUTPUT.md name the line, `saved`, the switch and the log, worded from the code that landed.

## Not chosen
- Integer division for tokens (Orc's first draft): graft rounds, and the count is taken as graft had it.
- A line when nothing ran: K 0 replaced no reading.
- Counting clippy's helpers: its lint list is over a thousand lines a run that no reader would read.
- A negative N: the line shows 0 and the JSON keeps both totals.
- A `counted` string with one total (Orc's first draft): the JSON is to say what was counted, and the per-rule list
  says it.
- The line on `cctao rules`: a baseline is named only for check; held for Bob.
- `[tm]` as the tag (2026-11-20): the program was `temperare`, and `tm` existed only where install made the link.
  Since Tao step 5 (develop 950c9cd) the program and the tag are both `cctao`.

## Once per session (tao 8)
Recorded in ADR 0030: the session's public name, and a check with no session.
- **The session** is `CCTAO_SESSION`, else `CODETEAM_SESSION` (the codeteam name, kept working), each when set and not
  empty. A name that is not a plain file name on unix and on Windows cannot name the session's keys file: one holding
  `/`, `\`, `:`, NUL or `..` anywhere is no session.
- **No session, every run counts.** With no session, no keys are read or written and every run counts as new: K and
  B are the check's own runs, and the log gains its line with `"session":null`.
- **A run counts once per session.** A run's key is the rule id, the engine, and the sorted list of the files it
  checked with each file's content hash, and the other files it read, also hashed (below). engines gives each RuleRun the files its run checked, sorted and relative
  to the rule file's folder, no hash (engines-run-files); cli hashes them for the key (cli-savings-once). A run whose key was already counted in this session counts 0: it adds
  nothing to K or B, and its `counted` entry has `chars` 0. The keys of a session are kept in
  `~/.local/state/cctao/sessions/<session>.keys`, one per line, appended (a session name that is not plain
  counts nothing, above). A store that cannot be read counts every run as new. A store
  that can be read but not written still holds keys that were really counted, so a run whose key it holds counts 0;
  a new run's key that cannot be written is dropped, so that run counts again next time. Both are silent, as the log
  is, and cctao never probes whether the store can be written. A symlink at its path is never written through; on Windows
  any reparse point counts as one.
- **A shared run** is keyed once, on the rule that carries it (the one it counts on, above): that rule's id and
  engine, with the union of the files of every rule sharing the run, which engines puts on the carrier's
  `RuleRun.files`. **A listed file cli cannot read** counts the run as new and writes no key for it. Both err toward
  counting a run again, never toward hiding one.
- **The files a run reads join its key, not only the files it checks.** A changed config gives new output, so it
  must not count as a repeat. engines gives each RuleRun, beside its checked files (the shape is the lane's), the
  other files its run read that exist, sorted and relative to the rule file's folder (a file outside it by its
  absolute path), no hash; cli hashes them into the key as it hashes the checked files, and a file cli cannot read
  counts the run as new, as above. They are:
  - the rule's `config` file, when the rule names one;
  - the config files the engine finds by itself for that folder, by the names and places its own documentation gives
    at the version ENGINES.md names (for example ruff's `ruff.toml`, `.ruff.toml` and `pyproject.toml`; pylint's
    `.pylintrc`, `pylintrc`, `pyproject.toml` and `setup.cfg`; SwiftLint's `.swiftlint.yml`; clippy's `Cargo.toml`,
    `clippy.toml` and `.clippy.toml`). The engines lead confirms each engine's list from its documentation, on a
    throwaway folder where the engine can show it, before coding it, and ENGINES.md names the list. ShellCheck finds
    none: cctao runs it with the rule's `--rcfile`, or with `--norc` when the rule names no config;
  - for ShellCheck, every script it is handed, whatever its name, so a script chosen by its shebang is keyed with no
    extension. cctao runs ShellCheck without `-x`, so it follows a sourced file only when that file is one of its
    inputs, which is keyed already; nothing else is added.
  A shared run's key holds the union of these files too.
- **The key's form** (ADR 0048): the rule id, the engine, the count of checked files and each one's path and content
  hash, then the count of read files and each one's path and content hash. A run whose checked files are given but
  whose read files are not gets no key and counts as new, as a file cli cannot read does. Keys written before the
  read files joined the key match no run, so each run counts once more in a session that began before that change.
- **No file cap.** cctao's baseline is already only the checked files' engine output (above), so Gortex's 8-file cap
  does not apply.
- Tests (rule 11): ZUT for no session, an empty session and a session name that is not plain, where no key is read
  or written and every run counts; `CCTAO_SESSION` winning over `CODETEAM_SESSION`. ZIT, on a HOME folder the test
  made, for the store's cases, since they read and write files: a first
  run, the same run again, the same rule after a file changed, the same rule after only its config file changed
  (counts again).

## cctao stats (2026-12-10)
Bob, 2026-12-10, through creator #6521/#6523/#6525 (ADR 0030): "the report is part of the tool's stats command
('<tool> stats',
with --since and --json; create it where the tool has none)"; "estimates labelled as estimates".
- `cctao stats [--since <period>] [--json]` reads `~/.local/state/cctao/savings.jsonl` and `savings.jsonl.1` and sums
  the tokens saved (B − X per line, never below 0) and the checks counted, per repository (the line's `folder`) and in
  total, over lines whose `time` is within the period. It reads only; it writes nothing and records nothing.
- `--since`: `<n>d` or `<n>h` back from now, `n` a whole number from 0 (`0d` and `0h` mean from now), or a date
  `YYYY-MM-DD` (from 00:00 UTC). Default `7d`. Anything else, a leading `+` or a date with a time among them, is a
  usage error, exit 2, naming the forms.
- **Text:** one line per repository, most saved first, `<folder>  <checks> checks  ≈ <saved> tokens saved`, then a
  total line, then one line saying the figures are estimates: characters / 4 of the engines' raw output less
  cctao's answer, an upper bound against reading that output whole. Thousands commas as in the line.
- **JSON:** one object, `{"since":"<UTC RFC 3339>","repositories":[{"folder":"..","checks":n,"tokens_saved":n}],
  "total":{"checks":n,"tokens_saved":n},"estimate":true,"method":"<the sentence above>"}`.
- It works whether the line is on or off. No log, no HOME, or no line in the period: zero totals, exit 0. A log line
  that does not parse is skipped; the count of skipped lines is given on stderr, once A line that does not parse
  counts as skipped whatever its time, since its time cannot be read. Exit 0 on any report.
- Recording off (`state = false`) stops new lines; `stats` still sums what is there.
- Tests (rule 11): ZUT over log text the test gives: sums, the period edge, both files, a bad line, `--json`, a bad
  `--since`. ZIT on a HOME the test made: a check then `cctao stats` shows it, with the line off.
