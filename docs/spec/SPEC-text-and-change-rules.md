# SPEC text and change rules (2026-12-12)

Governed by: MISSION-temperare-2026-11-16.md (What 2: it runs engines and parses nothing itself; "Rules, not
parsers. Every rule names an engine that does the reading"). Tao 1.2.0 features (global rule 17), built after 1.1.0
ships. The why is in ADR 0047.

moot is moving its push checks (moot's `scripts/push-checks.py`) onto Tao. Two kinds of rule are missing:
1. **text rules** over every file type, Markdown included: a pattern on any line, and a `path:N` reference that
   names no line;
2. **change rules** comparing the base and the working tree: a changed file that must add a line of a given shape.

The other change rule moot needs, a change that touches one set of files and must touch another, is git's
`co_change` (SPEC-scripted-checks, WO-engines-co-change). A rule waits on Ting when it needs the public surface:
house@3's `tm-change-public-without-spec` (ADR 0043).

Lanes:
- rules: one `Engine` variant, `Ripgrep`;
- engines: the ripgrep adapter and its entry; two more git checks, `line_refs` and `change_adds`;
- cli: the make accept cases;
- orc: the docs.

## WO-engines-ripgrep: a pattern on any line (rules for the variant; engines)
- **The engine:** ripgrep, rule-file name `ripgrep`, program `rg`. The rule's `check` is the pattern, in the syntax
  ripgrep reads by default (Rust's regex crate). A finding is one line that matches.
- **Params:** `ignore_case` (a boolean), and no other. Any other param, or an `ignore_case` that is not a boolean,
  makes the rule Failed before anything runs, as other engines' params do.
- **Which files:** the rule's files, as for every rule: the files git tracks and the untracked files git does not
  ignore, in the rule file's folder, that the rule's scope keeps (`Rule::applies`). cctao gives rg those files; rg
  does no file discovery of its own. Under `only` the files are cut to it, as for any engine that takes paths
  (SPEC-engines, WO-engines-narrow). A file rg reads as binary is skipped, as rg does by default.
- **The run:** `rg --json --no-config` with `-i` when `ignore_case` is true, then `-e <check> --` and the files.
  `--no-config` keeps a user's ripgrep config file out of the run. The run's folder is the rule file's folder. When
  the files are too many for one command line, the run is split and the answers are joined in path order.
- **The answer:**
  - exit 0 or 1 with JSON lines on stdout is an answer: each `match` record is a finding;
  - any other exit, or output that does not read, is Failed with its stderr, never clean;
  - a pattern ripgrep cannot compile is its exit 2, so Failed, with ripgrep's message.
- **A finding:** path relative to the rule file's folder; line as ripgrep numbers it; `what` is `matches <check>:
  <the line>`, the line with its line ending removed and cut to its first 200 characters. The line's text is part of
  `what`, so under `--base` a line that only moved is not new (SPEC-report WO-report-3 compares path and `what`).
  Kind, severity and fix are the rule's.
- **Not available:** no `rg` on PATH. The version probe is `rg --version`, whose first line is `ripgrep <version>`;
  the engines lead records the tested lines and the flag rows (`--json`, `--no-config`) in the code and in ENGINES.md
  (SPEC-engines-common, Tested versions only).
- **Runs:** one run per rule. Rules with the same files and the same `ignore_case` may share a run; a shared run
  is the engines lead's call (SPEC-engines-common, WO-engines-shared-runs).
- **Counting:** not counted in the tokens saved (SPEC-savings, under K).
- An example (moot's check b):

```toml
[[rule]]
id = "shared-no-private-path"
engine = "ripgrep"
check = "docs/(rulings|private)/|\\bcodeteam-jj\\b"
paths = ["Sources/**", "crates/**"]
fix = "Shared files must not name a private path or team machinery; say it without the path."
```

## WO-engines-line-refs: a `path:N` reference that names no line (engines)
- **The engine:** git, with a third check `line_refs`. Its param, required: `extensions`, a non-empty list of file
  extensions without the dot (`["rs", "swift", "md"]`). Any other param makes the rule Failed before anything runs.
  An extension is the tail of a path, so it holds only the path's characters other than `/` (below): an empty one,
  one starting or ending with `.`, or one holding any other character is refused before anything runs, with a why
  naming the extension.
- **A reference** is `<path>:<N>` or `<path>:<N>-<M>` on a line of one of the rule's files, where:
  - `<path>` is one or more of the characters `A-Z a-z 0-9 _ . / + -` and ends in `.<extension>` for one of
    `extensions`;
  - `<N>` and `<M>` are decimal numbers;
  - the character before `<path>` is not one of the path's characters; `+` is a path character everywhere.
  So a host and port (`localhost:8080`) or a version (`v1.2:3`) is not a reference, since neither ends in an
  extension the rule names.
- **Who reads** (ADR 0070, Bob 2026-12-21): git lists, ripgrep reads, cctao judges.
  - **git lists:** engines runs no git of its own; every git question goes through ccvcslib (SPEC-engines).
    ccvcslib's `tracked_entries` and `untracked_entries` (the untracked files git does not ignore) list the files;
    they are the files a reference can name.
  - **ripgrep reads:** the rule's files are searched for the reference pattern by `rg`, run as the ripgrep engine
    runs it (WO-engines-ripgrep: `--json --no-config`, the files given, split when too many, a file rg reads as
    binary skipped). Each `match` record gives the citing file and its line, and each of its
    submatches one reference, so two references on one line are two. Each named file's
    line count (its number of lines, a last line with no line ending counting as one, 0 for an empty file) is also
    rg's answer, not a read of cctao's; the flags are the engines lead's, recorded in the code and ENGINES.md.
  - **cctao judges:** from the listed files, the matches and the line counts, cctao resolves each reference as
    below. It reads no file's text and no file's structure: no Markdown, no code.
  - **Example:** `docs/guide.md` line 12 reads `see crates/rules/src/scope/scope.rs:4-12 for the fields`, and the
    rule's `extensions` holds `rs`. rg's match gives the reference `crates/rules/src/scope/scope.rs:4-12` at
    `docs/guide.md:12`. The path holds a `/`, so it is read from the rule file's folder, where git lists it; rg
    counts 9 lines in it, so the finding is `crates/rules/src/scope/scope.rs:4-12: past the end of
    crates/rules/src/scope/scope.rs (9 lines)` at `docs/guide.md:12`. `scope.rs:4-9`, or a file of 12 lines or more,
    gives none.
- **What a reference names:**
  - a path starting `./` or `../`: that path relative to the citing file's folder, only;
  - another path holding a `/`: that path relative to the rule file's folder; else relative to the citing file's
    folder; else every listed file whose path ends with `/<path>`;
  - a bare file name: every listed file with that name.
- **A finding:** one per reference that does not resolve, at the citing file and line, `what` being `<reference>:
  <why>`, the why one of:
  - `no file matches <path>`;
  - `line 0 names no line`;
  - `the range runs backwards`;
  - `past the end of <file> (<n> lines)`, when every file it can mean is shorter than its last line; with more than
    one such file, `past the end of every file it can mean (<n> files)`.
  Kind, severity and fix are the rule's.
- **What it leaves:** cctao reads no Markdown structure, so a reference inside a changelog section is checked like
  any other. A file that only records history (a `CHANGELOG.md`) is left out with the rule's `exclude`. Under
  `--base` with `only_with_base = true`, only the references a change adds are reported.
- **When it does not run:** the check itself needs no base: without `--base` it reads the working tree, as every
  rule does. A rule with `only_with_base = true` follows that key, as any rule does (SPEC-baseline,
  `only_with_base`): without `--base` it does not run and gives the only-with-base why. git absent is NotAvailable,
  as for every git check; where a ripgrep rule would be not available (no `rg`, or a
  version SPEC-engines-common's Tested versions only refuses), line_refs is NotAvailable with that why. The rule's
  `engine` stays `git`, so existing rule files do not change.
- **Runs and counts:** it runs alone, and no check run is counted, as for git's other checks (SPEC-savings, under K).
- An example (moot's check e):

```toml
[[rule]]
id = "md-line-refs"
engine = "git"
check = "line_refs"
paths = ["**/*.md"]
exclude = ["**/CHANGELOG.md", "docs/_public/**"]
only_with_base = true
fix = "Point the reference at the line it means, or drop the line number."
params = { extensions = ["rs", "swift", "py", "md", "toml"] }
```

## WO-engines-change-adds: a changed file that must add a line of a given shape (engines)
- **What it answers:** each file a change touches that matches `changed` must, in that change, add a line matching
  each of `adds`. The usual case is a governed document and its version line and changelog entry.
- **The engine:** git, with a fourth check `change_adds`. Its params, both required:
  - `changed`: a non-empty list of globs, read as `co_change`'s are;
  - `adds`: a non-empty list of patterns, in the syntax ripgrep reads (Rust's regex crate), so a pattern means the
    same in a `ripgrep` rule and here. A pattern that does not compile makes the rule Failed before anything runs.
  Any other param makes the rule Failed before anything runs. The refusals' words are the engines lead's, as
  `co_change`'s are.
- **The files:** A is the files changed since the base that match `changed` and that the rule's scope keeps, as
  `co_change` reads "changed" (SPEC-scripted-checks), less every file with nothing at its path now (a deleted file
  adds nothing) and every path that is not a regular file now (a symlink, a folder, a nested repository), which
  cannot hold the lines either; a symlink's target, where it is a changed file in scope, is judged itself, as
  SPEC-engines-common hands no symlink to ShellCheck. A file's added lines are the lines ccvcslib's change from the base to the working tree adds to it;
  every line of an untracked file is added. cctao matches each pattern against each added line, with its line ending
  removed.
- **A finding:** one per file of A and pattern of `adds` that no added line of that file matches.
  - **Path:** the file.
  - **Line:** the file's first added line; none when it has no added line (only lines removed, binary, or renamed
    with no edit).
  - **What:** `changed since the base without adding a line matching <pattern>`.
  - **Kind, severity and fix:** the rule's.
- **What it leaves:** it sees that a line of the shape was added, not what the line says: a version line that lowers
  or repeats the version passes, as does a changelog line for another version.
- **When it does not run:** with no base the rule is NotAvailable with the only-with-base why, never clean, as
  `co_change` is. A base that names no revision makes the rule Failed, as for `co_change`.
- **Runs and counts:** it runs alone, and no check run is counted, as for git's other checks.
- An example (moot's check a):

```toml
[[rule]]
id = "governed-doc-bumped"
engine = "git"
check = "change_adds"
paths = ["docs/**/*.md"]
exclude = ["docs/_public/**"]
fix = "Raise the version in the front matter and add a changelog entry naming it."
params = { changed = ["docs/**/*.md"], adds = ["^version: ", "^#+ .*[0-9]+\\.[0-9]+"] }
```

## The git entry's checks
The git entry makes four checks: `test_ratio`, `co_change`, `line_refs` and `change_adds`. Any other is refused
before anything runs, the rule Failed with this why, `<check>` being the rule's check:

```text
git check `<check>` is not one git counts: the git entry checks only `test_ratio`, `co_change`, `line_refs` and `change_adds`
```

## What moot's checks become
- a (a governed document changed without its bump): `change_adds`, with what it leaves above.
- b (team machinery or a private path in a shared file): `ripgrep`.
- c (docs/_public out of step, or naming a private path): `co_change` from the published sources to
  `docs/_public`, and `ripgrep` over `docs/_public`. Whether the copy equals a fresh rebuild stays moot's own check:
  a rule names an engine, never a command line (mission, What 2).
- d (a raw SQLite open): `ripgrep`, or ast-grep for the code's shape.
- e (a `path:N` reference that names no line): `line_refs`.
- f (a public declaration changed with no SPEC change): house@3's `tm-change-public-without-spec`, once Ting ships
  its interface (ADR 0043).
- g (a test changed in one port only): `co_change`, one rule each way between the two ports' test folders.
- h (a public declaration removed without a new MAJOR): not in this spec; it needs Ting's surface.
- moot's trailers (`Interface-unchanged:`, `Port-tests:`) have no place in Tao: the rule file is the only home for
  an exception (product rules). A finding a change means to keep is an `[[exception]]`, counted in every report.

## Tests (rule 11)
- **ZUT:**
  - ripgrep: its param refusals; reading `--json` lines into findings (a match, a line over 200 characters, a
    non-UTF-8 line as ripgrep encodes it, no match), exit 2 and unreadable output as Failed, given the output.
  - `line_refs`: the reference pattern's edges (a host and port, a version, `+` in a path, a range, line 0, a
    backwards range); resolution of each path form against a given file list and line counts; the extension
    refusals; reading rg's match records (two references on one line) and its line counts, given the output.
  - `change_adds`: its param refusals, a pattern that does not compile, and the findings for given added lines (a
    pattern matched, one not matched, a file with no added line).
  - the git entry's refusal names the four checks.
- **ZIT:** each on files the test makes in a throwaway repository it removes:
  - ripgrep: a Markdown file and a Rust file with a match and a binary file skipped; `ignore_case`; a ripgrep config
    file named by `RIPGREP_CONFIG_PATH` changes nothing;
  - `line_refs`: a document citing a line that exists, one past the end, a bare file name meaning two files, and a
    `./` path; a file rg reads as binary is not searched, though a reference can name it; a named file's line count
    with and without a last line ending, and an empty file's, as rg gives them; `rg` absent is NotAvailable;
  - `change_adds`: a changed governed document with and without its version line, an untracked one, a deleted one,
    and the rule with no base NotAvailable.
- **Validation (cli):** `make accept` runs one rule of each on a throwaway repository and reads the report.
