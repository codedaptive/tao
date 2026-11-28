# SPEC report (Designer-Temperare, 2026-11-17)

Governed by: MISSION-temperare-2026-11-16.md (What 3, 4; Must match 4, 5, 6, 7, 8, 9; Done 2, 5, 7) and
CHARTER-tao.md (what it does 7; always true 4, 7). Depends on rules
and ccvcslib (report-ccvcslib, develop 36bca19; pinned at v0.2.1 since develop fe769e0); procio only in its tests (report-own-oid, develop 7cb9c0b).
Takes engines' outcomes as `Vec<(rule id, rules::RuleOutcome)>`, handed in by cli; the type lives in rules
(WO-rules-7, S-14), so report needs no dependency on engines.

## Interface: report's own Oid and its error (report-own-oid, develop 7cb9c0b; fixes nqszozlvmkzltsmyznrmqputwtzqnnso#1)
- `report::Oid` is report's own type: a git object id of 40 or 64 lowercase hex digits. `Oid::parse(&str) ->
  Option<Oid>` is the only public way to make one; it has `as_str`, `Display`, and derives Debug, Clone, PartialEq,
  Eq, Hash, PartialOrd, Ord.
- `ReportError` is `Vcs(ccvcslib::VcsError)` (the working-copy top, the added lines or the untracked entries could
  not be asked) or `Folder { folder, why }` (the rule file's folder cannot be canonicalized or lies outside the
  repository). There is no Git variant.

## WO-report-1: the report
- Input: the `RuleFile`, the outcomes, and an optional base `Oid` with the repository path.
- `Report` (serde, the `--json` body): `findings` (kept), `silenced` (each finding with the exception that matched
  it), `exceptions_in_force` (count, from `RuleFile::exceptions_in_force`, always present, mission 4),
  `not_available` (rule, engine, why), `failed` (rule, engine, code, stderr tail), `base` (the Oid or absent),
  `counts` (findings by severity and by kind; silenced; not available; failed).
- Order: findings sorted by path, line, col, rule. Same input, same report (safe to repeat, mission 7).

## WO-report-2: exceptions
- Each finding: `RuleFile::exception_on` (the finding and the report's day, UTC) → silenced, else kept.

## WO-report-3: new violations only (Done 2)
- With a base: ccvcslib's `added_lines(top, base, [])`, plus every untracked, not-ignored file as wholly added
  (ccvcslib's `untracked_entries`), both asked at the repository top (`working_copy_root`), so a subfolder rule file
  still covers the whole working copy. A finding is kept when its path (re-rooted to the repository top) is in
  that map and its line lies in an added range. A finding under an untracked `dir/` entry (a nested repository) counts as
  wholly added (S-19). A finding in an untouched line is dropped, not counted.
- A base that does not resolve (`rev_parse` None) is an error for cli to report, never an empty report.

## WO-report-4: text form
- `render_text(&Report) -> String`: one block per finding:
  `<path>:<line>[:<col>]  <severity> <kind> <rule>[  owner <owner>]` / `  <what>` / `  fix: <fix>`; a finding
  with no line (cargo-audit's on `Cargo.lock`) starts `<path>` alone, with no line or column (report oxyztkqz,
  Coord-report #2567, Orc #2568); then one line per not-available and failed rule; then the `engines: ...` line, each engine that ran with its
  version, as report-k1174 prints it (SPEC-baseline WO-report-baseline; Coord-report #1191, Orc #1194). An engine
  that ran is one tm found and probed for its version, whatever its rules came to; an absent engine (not on PATH, no
  adapter in this build) is left out and shows only in not_available (Orc RULING #1369, cli-engines-ran #1310). Then
  the counts line
  (`N findings (E error, W warning; S security), X silenced, K exceptions in force, A not available, F failed,
  P not applicable, C covers nothing, Y expired`, as render_text.rs:22-24 prints it on develop).
  The closing next-step line is cli's.
- **Not-applicable rules in text are a count only** (Bob #2235, 2026-11-21; replaces S-57's one line per rule): the
  text prints no `not applicable:` line. The counts line carries `P not applicable` where it stands today (after
`F failed`, before `C covers nothing` and `Y expired`), always printed, `0` included, so a
  rule that checked nothing still shows in the output an agent reads by default. The list stays in `--json`
  (`not_applicable`, unchanged) and in `tm rules` (SPEC-cli, WO-cli-rules-not-applicable). Why: a repository that
  takes a set lists one line for every rule of a language it does not hold; on a one-file Python repository taking
  standard@1, 39 of 55 lines were these, and the output was 1,212 tokens against 487 of raw engine output, saving
  nothing (Bob #2235). Done when the text has no `not applicable:` line and, on that repository, `tm check` prints
  less than the engines' raw output (the tokens-saved line shows a saving above 0).
- The other lists keep one line per entry: `covers nothing: <rule> (<engine>)` (exit 6, the repository's own rule
  to fix) and `expired: <rule> <path> (expired <date>)`, each with its count in the counts line.

## WO-report-5: watch rules (Tao plan step 4.2; CHARTER-tao, always true 7; Orc #3951 (B))
- A rule whose severity is `watch` (SPEC-rules WO-rules-9) runs as any rule does. Every outcome of it is set apart
  before the report is built: its findings, kept or silenced, its not-available or failed outcome, and its place
  among the covers-nothing or not-applicable rules. None of them reaches `findings`, `silenced`, `silenced_by_rule`,
  `not_available`, `failed`, `covers_nothing`, `not_applicable` or `counts`, in text or JSON. So no exit code comes
  from a watch rule, an absent or failed engine included, since cli's `exit_code` reads only those lists. Its
  outcomes go into the telemetry record alone (WO-report-6).
- With `--base` a watch rule's findings are cut to the added lines, as every rule's are.
- Exceptions stay counted as the rule file's: `exceptions_in_force` and `expired` count every `[[exception]]`, a watch
  rule's included, because they say what the rule file holds and an exception past its date must show (CHARTER-tao,
  always true 4). A watch rule's finding that an exception covers counts in that rule's `silenced` in the record,
  never in the report.
- As built (report squash kmoxqlux, develop e6debc1): a rule is watch when its `Rule.severity` in the rule file is
  `Severity::Watch`, read over `RuleFile::rules_in_order`, so a not-applicable rule counts too; an outcome whose id
  the file lacks is not watch. It is set apart after the exceptions and after the record is taken. `out_of_play` is
  unchanged and still returns watch rules, for `tm rules`.
- The `engines:` line and the report's `engines` keep an engine that ran only watch rules (Orc #4063): the line
  names what ran, whatever its rules came to (WO-report-4), never a finding, and the telemetry line, where the watch
  findings go, needs that engine's version.

## WO-report-6: the telemetry record's rules (Tao plan step 4.1; CHARTER-tao, what it does 7; Orc #3951 (A))
- Bob, 2026-11-24: "The tao findings should be considered data collected as telemetry for that repo." report gives
  the record's `rules` list; cli adds the run's own fields and writes the line (SPEC-cli WO-cli-5). report reads no
  clock and writes nothing.
- Built from the rule file and the same outcomes the report is built from, after the exceptions and, with a base,
  after the added-lines filter. One entry per rule the run selected (after `--kind`), watch rules included, in
  rule-file order (`RuleFile::rules_in_order`, so a set's not-applicable rules keep their place). In a run every
  selected rule has an outcome (engines runs every rule it is given); a rule handed in with none fits no state and is
  left out (report #3994, Kong):
  `{"rule", "engine", "severity", "state", "why", "findings": [{"path", "line", "what"}], "silenced"}`.
  As built (report squash uwntszxt): `Report.record: Vec<RuleRecord>`, `#[serde(skip)]`, so `--json` is unchanged;
  `RuleRecord`, `RuleState` and `RecordFinding` are public, and cli writes the list (SPEC-cli WO-cli-5).
  - `severity`: `error`, `warning` or `watch`, after the rule file's overrides, as rules' `Severity::name` gives it
    (report's own severity_name is gone, kmoxqlux).
  - `state`: `ran` (the engine ran, with findings or none), `not_available`, `failed`, `not_applicable` or
    `covers_nothing`. A rule the report sets aside as not applicable or covering nothing has that state, whatever its
    engine came to, as the report itself decides it; any other rule takes the state of its first outcome.
  - `why`: for `not_available` and `not_applicable`, the report's why; for `covers_nothing`, the engines' no-file why
    handed in with the rule (the report's own covers-nothing list carries none); null for `ran` and `failed`.
  - `findings`: the rule's kept findings, in the report's order: `path` relative to the rule file's folder, `line`
    (null when the engine gives none), `what`.
  - `silenced`: how many of the rule's findings an exception covered.
- The record carries no fix text, owner or column: those belong to the rule and the rule file, which the commit holds.

## Tests (rule 11)
- ZUT: exception matching into silenced; the base filter on a given added-lines map; ordering; counts; text form.
- ZUT, watch (WO-report-5): a watch rule's finding, silenced finding, not-available, failed, covers-nothing and
  not-applicable outcome each reach no list and no count, text and JSON; an exception of a watch rule still counts in
  force, and past its date in expired.
- ZUT, the record (WO-report-6): each state with its why; rule-file order with a set-aside rule in its place; a watch
  rule's findings and silenced count; with a base, only the added-lines findings.
- ZIT: the base filter on a throwaway repository with one violation committed at base and one added after (and one
  in a new untracked file).
