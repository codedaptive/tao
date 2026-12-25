# SPEC declared resolutions (2026-12-12)

Governed by: MISSION-temperare-2026-11-16.md (What 2: it runs engines and parses nothing itself; "Rules, not
parsers. Every rule names an engine that does the reading"), and Bob's brief "Jin refuses waste"
(`~/dev_docs/forge-design/jin-refuses/BRIEF-2026-12-12.md`, 2026-12-12 17:00, creator #8250): "Tao (one lane): a rule
that checks each declared resolution holds (file stem = its one function, no name twice)". The why is in ADR 0050.

Ting binds a call its graph cannot see when the project declares it: a `resolve` entry in `ccting.json` (SPEC-ting-server
rule 68, in Ting's repository; awaiting Bob's approval with this spec). A declared call binds only when exactly one
target matches; with none or several, Ting leaves that call unresolved and Jin refuses to pick its tests. This rule
reports, before any of that happens, each declaration that would not hold.

Lanes:
- engines: ast-grep's resolve mode, below.
- rules: nothing. The rule uses the ast-grep engine and params any rule may carry; it lives in the project's own
  rule file, not in a baseline set.
- orc: the docs.

## WO-engines-ast-grep-resolve: each declared resolution holds (engines)
- **The rule** names the engine `ast-grep`, as its count mode does (SPEC-baseline, WO-engines-ast-grep-count). Its
  `check` is an ast-grep rule YAML that matches each module-level Python function definition, decorated or not,
  `async` or not, and binds the function's name to the metavariable `NAME`. The engines lead writes that YAML,
  proves it on a throwaway folder against ast-grep's tested line, and gives it in ENGINES.md, so a project copies it
  as it is. Its param `resolve`, required for this mode: the path of Ting's config, relative to the rule file's
  folder (normally `"ccting.json"`). `resolve` with any other param, or `resolve` with `count`, is refused before
  anything runs, with a why naming the param.
- **Who reads:** ast-grep reads the Python files (`ast-grep scan --rule <check> --json=stream` over the files below)
  and gives each match's file, line and `NAME`. cctao reads the `resolve` list from the config file, as it reads the
  rule file: a JSON document, not code. cctao parses no source.
- **The declarations:** the config's `resolve` list, in Ting's form: each entry `{"language": "python", "call":
  "<receiver>.<name>", "to": ["<glob holding <name>>", ...]}`. Entries are numbered from 1 in the order given.
  - An entry Ting cannot read is a finding at the config file, with no line: `resolve entry <n>: <why>; Ting skips
    it`, the why one of `language <language> is not python`, `call is not <word>.<name>`, `to is not a list of globs
    holding <name>`. Only Python is declared today, as in Ting's spec; another language is added there first.
  - The config absent, or holding no `resolve` list or an empty one: the rule checks nothing. The engine gives the
    no-files stop with the why `<config> declares no resolve entries`, so the report lists a repository's own rule
    as covering nothing (exit 6, as an own rule whose paths match no file; SPEC-baseline), and a baseline set's as
    not applicable. The report does not change. The config that is not JSON, or a `resolve` that is not a list: the rule
    is Failed with the reader's why.
- **The files of an entry:** the rule's files (the files git tracks and the untracked files git does not ignore, in
  the rule file's folder, that the rule's scope keeps, leaving out any path with a part whose name starts with a
  dot, as for every file cctao hands ast-grep: SPEC-engines, ADR 0120) from whose path one of the entry's `to` globs captures a name
  (`rules::glob_capture`, SPEC-rules WO-rules-3: `<name>` is one non-empty run within a path component, and when
  several splits fit it begins as late as the path allows and then takes the most). The captured text is the file's
  declared name; a file whose declared name is not a Python identifier is not one of the entry's files. A file one
  entry's two globs both match counts once. A glob that holds `<name>` more than once, or only inside `[..]` or after
  a backslash, captures nothing and gives the entry no files; that is no finding, since Ting still reads the entry.
- **A finding,** placed at the file, for each of:
  1. **Its one function** (Bob: "file stem = its one function"): a file of an entry whose module-level functions are
     not exactly one function named its declared name. Line: its first module-level function's line, or none when it
     has none. What: `resolve entry <n> (<call>) declares <name> here, but the file defines <the names, in order, or
     "no module-level function">`.
  2. **No name twice** (Bob: "no name twice"): a declared name that two or more files of one entry give. One finding
     per such file, with no line. What: `resolve entry <n> (<call>) declares <name> in <k> files (<the others'
     paths>); Ting binds none of them`.
  A file can carry both. A declared name a call never uses is not a finding: the rule checks the declarations, not
  the calls.
- **When it does not run:** ast-grep absent is NotAvailable, as for every ast-grep rule. The rule needs no base;
  under `--base` it runs on the base too and is compared as any rule is (SPEC-report WO-report-3).
- **Runs and counts:** one run per rule, counted as ast-grep's other runs are (SPEC-savings). The config file is one
  of the files the run reads (SPEC-savings, The files a run reads join its key).
- An example, for Dan's `host.<name>` wiring:

```toml
[[rule]]
id = "ting-declared-resolutions-hold"
engine = "ast-grep"
kind = "quality"
check = "ast-grep/python-module-functions.yml"
paths = ["**/*.py"]
severity = "error"
fix = "Give each declared file one module-level function named as the file, and one file per name; or change the resolve entry in ccting.json."
params = { resolve = "ccting.json" }
```

## Tests (rule 11)
- **ZUT** (engines), given ast-grep's output and the config's text: each unreadable-entry why; the config absent,
  empty and not JSON; a file whose declared name is not an identifier; a file with its one function (no finding),
  with two functions, with one of another name, with none; a name two files give; the param refusals.
- **ZIT** (engines), on files the test makes in a throwaway repository it removes: Dan's shape, `host.<name>` to
  `bin/land_v55/**/<name>.py` and `share/<name>.py`, with a `die.py` under both (two findings), a file holding a
  helper beside its function (one finding), and a file that holds (none).
- **Validation (cli):** `make accept` runs the example rule on a throwaway repository and reads the report.
