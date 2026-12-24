# The rule file

`tao.toml` holds every rule a repository checks and every exception to one. It is the only place a rule or
an exception lives: neither is ever a comment in the code. A rule is written there, or comes from a baseline set
built into `cctao` that the file takes ([Baseline sets](#baseline-sets)).

## Where it is

- `cctao` reads `tao.toml` at the top of the git repository that holds the current folder.
- `--rules <path>` names another file, anywhere. A relative path is taken from the current folder.
- Every path inside the file (a rule's `paths`, a kit's `paths`, an exception's `path`, an ast-grep `check`, a
  `config`) is relative to the folder the rule file is in. The engines check that folder, and every finding's path
  in a report is relative to it. `cctao rules --loosened` reads an absolute `check` or `config` inside the
  repository as its path relative to the rule file's folder; `cctao check` still refuses an absolute ast-grep
  `check` ([`ENGINES.md`](ENGINES.md)).

## A whole file

```toml
version = 1
owner = "platform"

[kits.app]
paths = ["app/**"]
owner = "app-team"

[kits.deploy]
paths = ["deploy/**"]
owner = "deploy-team"

[[rule]]
id = "no-bool-compare"
engine = "clippy"
check = "clippy::bool_comparison"
fix = "Use the bool itself: `if x`, not `if x == true`."

[[rule]]
id = "clippy-warnings"
engine = "clippy"
check = "warnings"
severity = "warning"
fix = "Fix what clippy names."
params = { allow = ["clippy::module_inception"] }

[[rule]]
id = "no-force-cast"
engine = "swiftlint"
check = "force_cast"
config = ".swiftlint.yml"
paths = ["Sources/**/*.swift"]
exclude = ["**/Generated/**"]
fix = "Use `as?` and handle nil."

[[rule]]
id = "no-hardcoded-password"
engine = "ruff"
check = "S105"
kind = "security"
fix = "Read the secret from the environment or the keychain."

[[rule]]
id = "no-stored-bool"
engine = "ast-grep"
check = "rules/no-stored-bool.yml"
paths = ["**/*.swift", "**/*.rs"]
kits = ["app"]
fix = "Store a bitmap field; expose the Bool as a computed accessor."
params = { entity_types = ["Order", "Invoice"] }

[[rule]]
id = "git-only-in-deploy"
engine = "ast-grep"
check = "rules/git-only-in-deploy.yml"
paths = ["**/*.rs"]
outside_kits = ["deploy"]
fix = "Run git through the deploy kit; only deploy starts git."

[[rule]]
id = "layers-rust"
engine = "cargo-metadata"
check = "layers"
severity = "error"
fix = "Depend only on packages in your own layer or below: move the shared code down, or place the package in its real layer."
params = { layers = ["packages/libs", "packages/kits", "packages/apple", "apps"], place = { "packages/libs/LatticeLib/rust-providers" = "packages/kits" } }

[[rule]]
id = "interface-doc"
engine = "git"
check = "co_change"
severity = "warning"
fix = "Update docs/INTERFACE.md to match the public surface you changed, or say in the change why it needs none."
params = { changed = ["crates/*/src/lib.rs"], with = ["docs/INTERFACE.md"] }

[[exception]]
rule = "no-force-cast"
path = "Sources/Legacy/Bridge.swift"
what = "Force casts"
reason = "the bridge is rewritten in 2.0"
approved = "who approved it"
expires = "2027-03-31"
```

## The top level

| Key | Required | Meaning |
|---|---|---|
| `version` | yes | The integer `1` |
| `owner` | when any rule has `kind = "security"` | Who owns a finding in a file no kit holds. A blank string counts as none |
| `[kits.<name>]` | no | A named set of paths |
| `baseline` | no | The baseline sets the file takes, a list of `"name@version"` strings such as `["standard@1"]` ([Baseline sets](#baseline-sets)) |
| `settings_win` | no | `"project"` (the default) or `"tao"`: which ruff settings win where the project's own ruff settings and the rule file's ruff rules disagree. With `"project"` the project's `ignore` and `per-file-ignores` hold for the rule file's ruff rules too; with `"tao"` those rules run on a copy of the settings without them, so only each rule's own `ignore` and `per_file_ignores` params apply ([`ENGINES.md`](ENGINES.md#ruff)). Another value is the problem `unknown settings_win "<value>"`, fix `Use "project" or "tao".` |
| `[[override]]` | no | One change to one rule of a taken set; at most one per rule ([`[[override]]`](#a-change-to-a-sets-rule-override)) |
| `[[rule]]` | no | One rule; as many as you need |
| `[[exception]]` | no | One approved exception; as many as you need |
| `[approvals]` | no | How an exception's approver is checked: `by = "author"` or `by = "signature"` ([Approvals](#approvals-approvals)) |

Any other key is a problem.

## A kit: `[kits.<name>]`

| Key | Meaning |
|---|---|
| `paths` | Globs. The kit holds every file that matches one. A kit with no paths holds nothing |
| `owner` | Who owns a finding in this kit's files. A blank string counts as none |

A kit does two jobs. A rule can be limited to kits (`kits`) or kept out of them (`outside_kits`), and a kit can name
the owner of the findings in its files.

## A rule: `[[rule]]`

| Key | Required | Meaning |
|---|---|---|
| `id` | yes | The rule's name in every report. One or more of `a-z`, `0-9` and `-`. No two rules share an id. It may not start with `tm-`, which is kept for the rules of baseline sets |
| `engine` | yes | `clippy`, `swiftlint`, `ruff`, `ast-grep`, `shellcheck`, `git`, `ting`, `golangci-lint`, `pylint`, `clang-tidy`, `vulture`, `periphery`, `gitleaks`, `cargo-audit`, `eslint`, `mypy`, `pmd`, `detekt`, `rubocop`, `phpstan`, `dart`, `markdownlint`, `yamllint`, `actionlint`, `hadolint`, `vale`, `stylelint`, `sqlfluff`, `cargo-metadata` or `swift-package`, exactly as written here. What each runs: [`ENGINES.md`](ENGINES.md). `markdownlint` runs the program `markdownlint-cli2`. A `ting` rule is "not available" today, and `tessera`, its old name, is an unknown engine ([`ENGINES.md`](ENGINES.md#ting)). A `git` rule needs `--base`, except one whose check is `line_refs` ([`ENGINES.md`](ENGINES.md#git)). A `cargo-metadata` or `swift-package` rule checks the layer direction of Rust or Swift packages ([`ENGINES.md`](ENGINES.md#cargo-metadata)) |
| `check` | yes | What the engine is asked. See below |
| `fix` | yes | The text shown with each finding of this rule |
| `severity` | no | `error` (the default), `warning` or `watch`. A `watch` rule runs, and nothing it gives is reported: its findings, and its engine being absent or failing, are in no list and no count, and it never sets an exit code ([`OUTPUT.md`](OUTPUT.md#cctao-check-as-text)) |
| `kind` | no | `quality` (the default) or `security` |
| `paths` | no | Globs. The rule covers files that match one. Absent or empty: every file |
| `exclude` | no | Globs. The rule never covers a file that matches one |
| `kits` | no | Kit names. The rule covers only files held by one of these kits |
| `outside_kits` | no | Kit names. The rule never covers a file held by one of these kits |
| `config` | no | The engine's own config file, passed as written: to `swiftlint`, `ruff`, `golangci-lint`, `gitleaks`, `eslint`, `rubocop`, `sqlfluff` and `stylelint` as `--config`, to `pylint` and `shellcheck` as `--rcfile`, and to `clang-tidy` as `--config-file`. For `mypy`, `detekt`, `phpstan`, `actionlint`, `hadolint`, `yamllint` and `vale` it is the config the run is built on, taken from the rule file's folder, in place of the one `cctao` would find in the repository; each engine's section of [`ENGINES.md`](ENGINES.md) says how it reaches the engine. The other engines do not take one: `vulture` and `periphery` read no config of the repository's, `pmd` and `dart` are not given it, and a `markdownlint` rule that names one fails |
| `params` | no | A table of values for the engine. See below |
| `only_with_base` | no | `true` or `false` (the default). With `true` the rule reports only what a change adds, so it needs `--base`. Without `--base` the rule reports nothing, not even a failure, and is listed under `not_applicable` ([`OUTPUT.md`](OUTPUT.md#new-findings-only---base)) |
| `enforces` | no | Text: the practice the rule enforces. Read and checked to be a string; no report prints it |
| `leaves` | no | Text: what the rule's check does not cover. Read and checked to be a string; no report prints it |

Any other key is a problem.

### `check`

| Engine | `check` is |
|---|---|
| `clippy` | One lint the toolchain lists, such as `clippy::bool_comparison` (`-` and `_` are read alike), or `warnings` for every warning `cargo clippy` reports with a lint code. Not a lint group such as `clippy::pedantic`, and not a `rustdoc::` lint |
| `swiftlint` | One SwiftLint rule identifier, such as `force_cast`. For a custom rule, its own identifier, not `custom_rules` |
| `ruff` | A rule code (`E711`), a code prefix (`E7`, `F`), `ALL`, or several of these joined by commas with no spaces (`E711,F401`). Not a rule name |
| `ast-grep` | The path of an ast-grep rule file (YAML) inside the rule file's folder. Every match of that file is a finding |
| `shellcheck` | One ShellCheck code, `SC` then digits, such as `SC2086`. Not a list of codes |
| `git` | `test_ratio` (how many lines of test a change adds for each line of code), `co_change` (a change that touches one set of files must touch another), `change_adds` (each changed file of a set must add a line of a given shape) or `line_refs` (each `path:N` reference in the rule's files must name a line) |
| `pylint` | One pylint message id, a letter `C`, `R`, `W`, `E`, `F` or `I` and four digits, such as `C0121`. Not a symbol such as `singleton-comparison`, and not an old id pylint renamed |
| `clang-tidy` | One clang-tidy check name, such as `bugprone-branch-clone`. Not a glob, a list or a name starting with `-` |
| `golangci-lint` | golangci-lint linter names: one (`staticcheck`), or several joined by commas with no spaces (`staticcheck,govet`). Not a linter's own check such as `SA1019`, and not `typecheck` |
| `gitleaks` | gitleaks rule ids: one (`aws-access-token`), or several joined by commas with no spaces. Not `ALL` |
| `cargo-audit` | An advisory id (`RUSTSEC-2023-0071`) or a kind: `vulnerability`, `unmaintained`, `unsound`, `notice`, or `all` for every advisory. Not `yanked` |
| `vulture` | One vulture code: `V101` to `V107` or `V201`, such as `V104` for an unused import. Not flake8's `F401` or `F841` |
| `periphery` | One Periphery result hint, written as Periphery writes it (`unused`, `assignOnlyProperty`, `redundantProtocol`, `redundantConformance`, `redundantPublicAccessibility`, `superfluousIgnoreCommand`), or `all` for every result |
| `eslint` | One ESLint rule id, such as `no-var` or `@typescript-eslint/no-explicit-any`. Not a list |
| `mypy` | One mypy error code, lower-case words joined by `-`, such as `arg-type`. Not a list |
| `pmd` | PMD Java rule references: one rule (`category/java/bestpractices.xml/UnusedPrivateField`), a whole category (`category/java/design.xml`), or several joined by commas with no spaces. Not a ruleset file or URL, and not another language |
| `detekt` | detekt rule names and rule-set names from `cctao`'s list of detekt 1.23.8's rules: one (`MagicNumber`), or several joined by commas with no spaces. Not a rule that needs type resolution, so of the rule sets only `comments` and `empty-blocks` |
| `rubocop` | Full cop names: one (`Lint/UselessAssignment`), or several joined by commas with no spaces. Not a department such as `Style` |
| `phpstan` | A PHPStan level: `0` to `10`, or `max`. Not one of PHPStan's own rules |
| `dart` | One diagnostic code or lint name, in lower case, such as `unused_local_variable`. A lint must be enabled in the `analysis_options.yaml` |
| `actionlint` | One actionlint kind, such as `expression` or `shellcheck` |
| `sqlfluff` | One sqlfluff rule code (`LT01`), name (`layout.spacing`), group (`layout`) or alias. Not a list |
| `hadolint` | One `DL` code from `cctao`'s list of hadolint 2.15.1's codes, such as `DL3006`. Not an `SC` code |
| `yamllint` | One yamllint rule id, such as `line-length` |
| `vale` | One Vale rule, written `Style.Rule`, such as `Vale.Spelling`, of a style the repository's Vale config uses |
| `stylelint` | One stylelint rule name, such as `color-no-invalid-hex`, that the repository's stylelint config turns on |
| `markdownlint` | One markdownlint rule from `cctao`'s list of markdownlint 0.42.2's rules, by its id (`MD013`) or an alias (`line-length`). Not a tag such as `headings` |
| `cargo-metadata` | `layers`, the only check it has: no package depends, by path, on a package in a higher layer |
| `swift-package` | `layers`, the only check it has, as for `cargo-metadata` |
| `ting` | Required like any other, and not used today: nothing is run |

A finding is kept only when it can be matched back to `check`: for clippy, SwiftLint, pylint and clang-tidy the
engine reports exactly that lint, identifier, message id or check; for ruff the diagnostic's code starts with one of
the parts of `check`; for golangci-lint the issue comes from one of its linters; for gitleaks the result's rule id
is one of the parts of `check`; for cargo-audit the advisory has that id or kind (any, for `all`); for vulture the
message is of that code's kind; for Periphery the result carries that hint (any, for `all`); for ShellCheck the
comment has that code. For ESLint, mypy, dart, actionlint, hadolint, yamllint, Vale, stylelint and markdownlint the
finding carries that rule id, error code, code, kind or rule; for RuboCop its cop is one of the check's; for detekt
its rule is one the check picks. PMD, PHPStan and sqlfluff are run with the check alone, and everything they report
is kept.

These are checked when the rule runs, not when the rule file is read. A `check` that cannot be matched (a clippy
lint group, `custom_rules`, a ruff rule name, an ast-grep file outside the rule file's folder, a ShellCheck `check`
that is not one code, a git `check` other than `test_ratio`, `co_change`, `line_refs` and `change_adds`, a `cargo-metadata` or `swift-package`
`check` other than `layers`, a pylint symbol or old id, a clang-tidy glob or list,
a golangci-lint check code, a gitleaks `ALL`, a cargo-audit `yanked`, a vulture code it does not have, a Periphery
hint it does not print, and for each engine from `eslint` to `markdownlint` a `check` that is not shaped as the
table says, such as a list where one name is asked for, a PMD ruleset file, a RuboCop department or a PHPStan
`check` that is not a level) makes the rule
"failed", exit 5, with the reason in the report. A `check` the installed clippy, SwiftLint, ruff, pylint,
clang-tidy, golangci-lint, gitleaks, ESLint, mypy, PMD, detekt, RuboCop, PHPStan, dart, actionlint, sqlfluff,
yamllint, Vale or stylelint does not know (a misspelt name, or one newer than that engine), an advisory id
cargo-audit's local advisory database does not hold, and a ShellCheck code, detekt name, hadolint code or
markdownlint rule not on `cctao`'s list for that engine,
make the rule "not available", exit 3, with a reason naming the engine, its version and the check. Neither reads as clean, and `cctao rules` reports neither, since it runs no
engine. [`ENGINES.md`](ENGINES.md) has each case.

### `params`

- **clippy:** `allow`, a list of lints left out, such as `{ allow = ["clippy::module_inception"] }`; and `max_nesting`, a
  whole number from 1 to 1000, read only with check `clippy::excessive_nesting`. Any other name makes the rule fail,
  so a misspelt `allow` cannot pass unnoticed.
- **ast-grep:** names for the rule file's placeholders. Each `{{name}}` in the YAML is replaced by the param of that
  name before ast-grep runs. A string goes in as written. A list of strings goes in as its items joined by `|`, each
  escaped so it matches literally, which drops into a `regex:` line as "any of these". A `{{name}}` with no param of
  that name makes the rule fail, and so does a param the YAML never names as `{{name}}`, so a misspelt param name
  cannot pass unnoticed. Two names are not placeholders: `count`, whose only value is `"setup-vs-tests"`, and
  `shared_setup`, a list of globs that needs `count`. `count` turns on count mode, which needs `--base`, reports
  only files the change adds lines to and counts each whole file ([`ENGINES.md`](ENGINES.md#ast-grep)); a bad value
  for either fails the rule. A third, `resolve`, the path of Ting's `ccting.json` relative to the rule file's
  folder, turns on resolve mode, which checks that each Python call the file declares will resolve; it takes no
  other param, and a value that is not a string fails the rule ([`ENGINES.md`](ENGINES.md#ast-grep)).
- **swiftlint:** `max_complexity`, a whole number from 1 to 1000, read only with check `cyclomatic_complexity`; and
  `max_lines`, a whole number from 1 to 100000, read only with check `file_length`. At most one threshold per rule;
  any other param fails the rule.
- **ruff:** `max_complexity`, a whole number from 1 to 1000, read only with check `C901`; and `ignore` and
  `per_file_ignores`, the rule's own silencers, which `cctao import ruff` writes from the project's settings
  ([`ENGINES.md`](ENGINES.md#ruff)). Any other param fails the rule.
- **shellcheck:** none; any param fails the rule.
- **git:** with `test_ratio`, `max_ratio`, a number from 0.1 to 100; `floor`, a whole number from 0 to 100000; and
  `test_paths`, a list of globs with at least one item. All three are required. With `co_change`, `changed` and
  `with`, each a list of globs with at least one item, relative to the rule file's folder; both are required. With
  `change_adds`, `changed`, a list of globs, and `adds`, a list of patterns in Rust's `regex` syntax, each with at
  least one item; both are required. With `line_refs`, `extensions`, a list of file extensions without the dot with
  at least one item; it is required. A missing one, a value out of range, a glob or pattern that does not compile
  and any other param fail the rule ([`ENGINES.md`](ENGINES.md#git)).
- **cargo-metadata, swift-package:** `layers`, required, the layer folders, lowest first, a list with at least one
  item; and `place`, optional, a table from a folder to one of the `layers` items, which puts that folder and
  everything under it in that layer. Each folder is relative to the rule file's folder and written plainly: no glob
  character, no empty or `..` part, not absolute; a trailing `/` and each `.` part are dropped. A missing `layers`, a
  folder not written plainly or given twice (the `layers` items and the `place` keys together), a `place` value that
  is not a `layers` item and any other param fail the rule ([`ENGINES.md`](ENGINES.md#cargo-metadata)).
- **pylint, clang-tidy, golangci-lint, gitleaks, cargo-audit, vulture, periphery:** none; any param fails the rule.
- **eslint, mypy, pmd, detekt, rubocop, phpstan, dart, actionlint, sqlfluff, hadolint, yamllint, vale, stylelint,
  markdownlint:** none; any param fails the rule.
- **ting:** none; any param fails the rule.

### Which files a rule covers

A rule covers a file when all of these hold:

1. the file matches one of `paths`, or `paths` is absent or empty;
2. the file matches none of `exclude`;
3. the file is in none of the `outside_kits` kits;
4. `kits` is absent or empty, or the file is in one of those kits.

An engine runs over the rule file's whole folder. Findings in files the rule does not cover are dropped, and so are
findings outside the rule file's folder, with one exception: a SwiftLint finding, or a result of an engine that
prints SARIF (PMD, detekt, hadolint, gitleaks), outside the folder fails the rule ([swiftlint](ENGINES.md#swiftlint),
[SARIF](ENGINES.md#what-holds-for-every-engine)).

A rule that covers none of the files git lists in the rule file's folder (the tracked files in the work tree and
the untracked files git does not ignore) runs nothing. One of your own covers nothing: the report lists it and the
exit is 6 when nothing ranks above it. A baseline set's rule is not applicable instead
([`ENGINES.md`](ENGINES.md#a-rule-that-covers-no-file)).

### Globs

- `*` stays within one folder: `*.py` matches `app.py` and not `src/app.py`.
- `**` crosses folders: `**/*.py` matches both.
- A glob is matched against the file's path relative to the rule file's folder, with `/` between its parts.
- A character with no glob meaning, such as `$`, matches itself: `**/*$` matches `src/a$` and not `src/a.rs`.

## Baseline sets

A baseline set is a list of rules built into `cctao`, with a name and a version. A rule file takes a set with the
top-level `baseline` key, and the set's rules are checked beside its own:

```toml
version = 1
baseline = ["standard@1"]

[[override]]
rule = "tm-python-complexity"
params = { max_complexity = 15 }

[[override]]
rule = "tm-python-print"
off = true
```

Each entry is a set's name, `@` and a whole-number version. A set is taken once, at one version. `cctao` carries
three sets: `standard` at three versions, `house` at two and `comments` at two:

| Set | Rules | State |
|---|---|---|
| `standard@1` | 53, every one `kind = "quality"` and `severity = "warning"` | Ready |
| `standard@2` | 63: `standard@1`'s 53, unchanged and in their order, then the ten comment rules of `comments@1`; 53 at `warning` and 10 at `error`, all `kind = "quality"` | Ready |
| `standard@3` | 63: `standard@2`'s 63, unchanged and in their order, except that the eight comment rules never find Jin's level line (`codechi:test`), as `comments@2`'s do | Ready |
| `house@1` | 36, 30 at `warning` and 6 at `error`, all `kind = "quality"` | Ready |
| `house@2` | 39: `house@1`'s 36, unchanged and in their order, then three that find register citations, each with `only_with_base = true`; 33 at `warning` and 6 at `error`, all `kind = "quality"` | Ready |
| `comments@1` | 10, the comment rules alone: `tm-change-adds-comment-rust`, `-swift`, `-python`, `-javascript`, `-typescript`, `-go`, `-c` and `-cpp`, and `tm-change-adds-doc-comment-rust` and `-swift`; every one `kind = "quality"`, `severity = "error"` and `only_with_base = true` | Ready |
| `comments@2` | 10: `comments@1`'s 10, unchanged and in their order, except that the eight comment rules never find Jin's level line (`codechi:test`) | Ready |

A file may take one version of `standard`, one version of `house`, or both, such as
`baseline = ["house@2", "standard@2"]`. A second entry of the same set is the problem `baseline set "<name>" is taken
twice`, whose fix is `Take each set once, at one version.` `comments@1` is for a repository that takes no other set: `version = 1` and `baseline = ["comments@1"]` is a
complete rule file. It goes with `standard@1` or either `house`; with `standard@2`, which already holds its ten rules,
each of them is the problem `rule "<id>" is in both standard@2 and comments@1`, whose fix is `Take only one of the two
sets.` The same holds for `comments@2`, and for either `comments` with `standard@3`, which also holds the ten rules. The comment rules report only lines a change adds, so they need `cctao check --base`. They never find a
tool directive, a comment a tool reads. Jin's level line on a test file's first line (`# codechi:test <level>`,
`// codechi:test <level>`) is one in `standard@3` and `comments@2` only: a released set never changes, so
`standard@2` and `comments@1` still find it, and a repository takes the line by moving its `baseline` entry to the
next version. A doc comment on a public item (Rust `pub`; Swift `public` or `open`) is found
by `tm-change-adds-doc-comment-rust` and `-swift` alone. A repository that publishes libraries documented in doc
comments keeps them there with an `[[override]]` of each doc rule whose `exclude` names the library roots, such as
`exclude = ["Packages/FactExtractionKit/**"]`: doc comments on public items are then allowed inside those roots and
still found everywhere else, and a plain comment is still found inside them. `off = true` allows them everywhere. Five rules of `house@1`
require params the file gives, and `house@2` holds the same five; until the file gives them, those five are not
applicable ([Required params](#required-params)).

The three rules `house@2` adds, `tm-house-no-register-citation-rust`, `-swift` and `-python`, are ast-grep warnings.
Each finds a comment (doc comments included; in Python, a docstring too), or a string literal inside test code, whose
text holds an R- or S-number (`R-369`), a D-number with or without its hyphen (`D438`), a MOOT fact id after the word
fact (`fact 1a2b3c4d`), or a label of Bob's name and a date in parentheses. A bare eight-hex id is not matched, since a
short commit id looks the same. Test code is read from the syntax: in Rust a `#[test]` function or a `#[cfg(test)]`
module, those two attributes exactly; in Swift a function marked `@Test` or a method of a class that names
`XCTestCase` in its own inheritance list; in Python a function named `test_*` or a method of a class named `Test*`.
Their `fix` is "Say the reason, or delete the comment." With `only_with_base` they report only lines a change adds:
without `--base` they are listed under `not_applicable`, so the citations already in a repository are never
reported. Each rule's `leaves` in the set's file says what it misses, such as a citation added inside a multi-line
comment whose first line did not change.

### The rules of `standard@1`

In the set's order:

| Family | Rules | Engine |
|---|---|---|
| Dead code: an unused item, import or variable | 5: Rust 3, Python 2 | clippy, ruff |
| Deprecated calls | 1: Rust | clippy |
| Suppressions written in the code | 11: one per language for Rust, Swift, Python, JavaScript, TypeScript, Go, C and C++; then a Rust `allow` with no reason, a SwiftLint disable left on for the rest of the file, and a Python `noqa` with no code | ast-grep for the first 8; then clippy, swiftlint, ruff |
| The rest: complexity (Swift, Python; `max_complexity = 10`), nesting (Rust; `max_nesting = 6`), `dbg!` (Rust), and in Python `print`, a bare `except`, a blind `except` and commented-out code | 8 | swiftlint, ruff, clippy |
| What a change adds: a sleep, a retry or a skipped test (Rust, Swift, Python, Go, JavaScript, TypeScript), a weaker assertion or a wider catch (the same without Go) | 28, each with `only_with_base = true` | ast-grep |

- Every rule has `paths` for its language's files. A rule for a language the repository does not have covers no
  file and runs nothing ([Which files a rule covers](#which-files-a-rule-covers)).
- The 28 rules of the last family report only what a change adds: without `--base` they report nothing and are
  listed under `not_applicable`.
- A set's ast-grep rules carry their YAML inside `cctao`. Their `check` is not a path in your repository
  ([`ENGINES.md`](ENGINES.md#ast-grep)).

The full list: `cctao rules` on a rule file that takes the set lists its rules, and each set's own rule file is in the
repository at `crates/rules/baseline/<name>/<version>/set.toml`, with its ast-grep YAML under `ast-grep/` and its
cases under `cases/` beside it.

### How a set's rules join the file's

- The rules of the taken sets come first, in `baseline` order and then each set's own order. The file's own rules
  follow. This is the order `cctao rules` lists them in, and the "rule-file order" of a report.
- Every rule of a set has an id that starts with `tm-`, and a rule of the file's own may not, so the two never share
  an id. To change a set's rule, write an `[[override]]`; a second `[[rule]]` cannot replace it.
- An `[[exception]]` may name a rule of a taken set, also one an override turned off.
- Once a set version is released it is frozen: a change to the set is a new version, such as `standard@2`.

### A change to a set's rule: `[[override]]`

| Key | Required | Meaning |
|---|---|---|
| `rule` | yes | The `id` of a rule in a set the file takes |
| `severity` | no | `error`, `warning` or `watch`, in place of the set's |
| `off` | no | `true` or `false` (the default). With `true` the rule is left out: it is not run, and neither `cctao rules` nor a report lists it |
| `paths` | no | Globs, in place of the rule's `paths` |
| `exclude` | no | Globs, in place of the rule's `exclude` |
| `params` | no | A table laid over the rule's `params` key by key: a key given here wins, and the set's other keys stand |

Any other key is a problem, so an override cannot change a rule's `engine`, `check`, `kind`, `config` or `fix`, and
cannot limit it to kits. Each rule takes at most one `[[override]]`.

### Required params

A set's rule can name params the repository must give. The rule file gives each one in the `params` of an
`[[override]]` for that rule; a value in the set's own `params` does not count. Until every one is given the rule
is not applicable: it is not run, `cctao check` counts it in text, and `cctao rules` (text and `--json`) and
`cctao check --json` list it under not applicable, not among the rules, with the why `required params not given: <names>; give them in the params of an [[override]] for "<rule id>"`.

No rule of `standard@1` requires a param. Five rules of `house@1` do, and the same five of `house@2`: four require
`entity_types` and one `own_package`, and the set declares each as a list of strings, such as
`params = { entity_types = ["Order", "Invoice"] }`. An `[[override]]` that gives a typed param as something else
is a problem ([below](#problems-of-baseline-and-override)).

### Keys only a set's own file has

| Key | Where | Meaning |
|---|---|---|
| `required_params` | a set's `[[rule]]` | The params the repository must give, as above. Each item is a name, or `{ name = "...", type = "string" }` or `{ name = "...", type = "strings" }` (a list of strings) for a typed one |
| `failing`, `passing` | a set's `[[rule]]` | The rule's two cases, which `cctao baseline test` runs ([`OUTPUT.md`](OUTPUT.md#cctao-baseline-test)). `failing = { files = [...], path = "...", line = N }` lists the case's files and the one finding it must give; `passing = { files = [...] }` lists files that must give none. Every rule of a set has both. A case may also carry `params`, such as the required params a repository would give; they are checked against the types in `required_params`, and `cctao baseline test` runs the case with them over the rule's own `params`. A case whose `params` lack a required param is not applicable and is not run. Each case of the five rules that require params, in `house@1` and in `house@2`, gives them |
| `retired` | a set's top level | Rule ids the set has retired. An id is never reused: a retired id is not a rule of the set, nor of another set taken with it. No set `cctao` carries retires an id |

In a repository's rule file each of these is an unknown key, which is a problem. `enforces`, `leaves` and
`only_with_base` are keys of any rule, a set's or your own.

### Problems of `baseline` and `[[override]]`

| Problem | When |
|---|---|
| `malformed baseline entry "<entry>"` | The entry is not a name, `@` and a whole number |
| `unknown baseline set "<name>"` | `cctao` carries no set of that name. The fix names every ready version of each set: `Use one of: comments@1, comments@2, house@1, house@2, standard@1, standard@2, standard@3.` |
| `unknown version <n> of baseline set "<name>"` | `cctao` carries the set, and not at that version. The fix names its ready versions, such as `Use one of: standard@1, standard@2, standard@3.` for `standard@4` |
| `baseline set "<name>" is taken twice` | A second entry for a set an earlier entry took, at any version |
| `rule "<id>" is in both <set> and <set>` | Two taken sets hold a rule of that id. Reported at the later entry |
| `baseline set <name>@<version> has a problem at <line>:<col>: <what>` | A fault in the set built into `cctao`, not in your file. The fix asks you to report it |
| ``[[override]] is missing `rule` `` | An `[[override]]` with no `rule` |
| `override of unknown baseline rule "<id>": no taken set holds it` | `rule` names no rule of a taken set: a misspelt id, one of the file's own rules, or a file with no `baseline` |
| `second [[override]] for "<id>"` | A rule has more than one `[[override]]` |
| `id "<id>" starts with "tm-", which is kept for baseline rules` | A `[[rule]]` of the file's own whose id starts with `tm-` |
| ``param `<name>` of baseline rule "<id>" must be a list of strings, not <type>`` | An `[[override]]` gives a param the set types as a list of strings as another TOML type. An item that is not a string reads `must be a list of strings; item <n> is <type>`, at the item; a param typed as a string reads `must be a string, not <type>` |

An entry gets the first of the first five that applies, in that order. A `baseline` that is not a list of strings,
an unknown key in an `[[override]]`, a value of the wrong type, a glob that does not compile and a `params.allow`
value that begins with `-` are problems as they are in a `[[rule]]`.

## An exception: `[[exception]]`

| Key | Required | Meaning |
|---|---|---|
| `rule` | yes | The `id` of a rule in this file, or of a rule in a baseline set the file takes |
| `path` | yes | One file, exactly, relative to the rule file's folder. Not a glob |
| `reason` | yes | Why the exception stands |
| `approved` | yes | Who approved it |
| `expires` | yes | The last day the exception holds, a string `"YYYY-MM-DD"`, such as `expires = "2027-03-31"`. The day is in UTC. An exception without it, or with a string that is not a real date written that way, is a problem |
| `what` | no | Limits the exception to findings whose message contains this text. Leave it out to cover every finding of the rule in the file; an empty `what` is a problem |

An exception has no line number, because line numbers drift. A finding is covered by the first exception in the
file with its rule and its path whose `what`, when given, is in the finding's message, and that has not expired.
An exception covers on its `expires` day and stops covering the day after, judged against today's date in UTC.
From then its findings are found again as if it were not there, unless a later exception in the file covers them.

A covered finding is silenced: it is not among the findings, it does not change the exit code, and it is counted.
`--json` lists it under `silenced` with the exception that covered it. Every report also gives the number of
exceptions in force: the exceptions that have not expired on the report's day, whether or not one was used in this
run. An exception still counts on its `expires` day. From the day after it is listed apart instead, as
`expired: <rule> <path> (expired <YYYY-MM-DD>)` in text and under `expired` in `--json`, and counted as expired
([`OUTPUT.md`](OUTPUT.md#cctao-check-as-text)). `cctao rules` judges them on the same day the same way: it lists the
exceptions in force, then the expired ones with their `expires` date ([`OUTPUT.md`](OUTPUT.md#cctao-rules)).

### Approvals: `[approvals]`

```toml
[approvals]
by = "author"
```

`[approvals]` is optional, at the top level. With `by = "author"`, the commit that made an exception must have the
approver's email as its author's email. With `by = "signature"`, git must judge that commit's signature good, and its
signer must name the approver's email; a good signature from a key of unknown validity, or an expired or revoked
one, does not count. Another word for `by`, a missing `by`, or any other key in the table is a problem. Without the
table, `approved` is text that `cctao` shows and does not check, so review a change to `tao.toml` as you review code.

**The approver.** `approved` names the approver as `Name <email>` (the email is the text between the last `<` and
the `>` after it) or as a bare email: one `@`, something on each side of it, and no white space. Emails are compared
with ASCII case ignored; `.mailmap` is not applied. With `[approvals]`, an `approved` that holds no email is a
problem: `approved names no email`, with the fix ``Write the approver as `Name <email>`, the email they commit or
sign with.``

**Which table governs, and what is checked.** Approvals are checked by `cctao check --base <rev>` and
`cctao rules --loosened --base <rev>`. The base's `[approvals]` governs when the base's rule file has one, else the
current file's, so a change cannot switch off or soften the check that judges it. Only the exceptions a change brings
are checked: those `cctao rules --loosened` lists as `exception_added` or `expiry_later`. An exception whose `reason`
or `approved` alone changed is not brought, and is not checked. Each one is checked against the commit that made it:
among the commits HEAD reaches and the base does not, the last one, not a merge, whose rule file holds that exception
and whose parent's does not. It is not verified, with one of these whys:

- `not committed`: no commit holds it; it is only in the working tree;
- `made in a merge`: only a merge made it;
- `approved names no email`: the base's table governs and the current file's `approved` holds no email;
- `author <email> is not the approver <email>` (`by = "author"`);
- `no good signature`, or `signed by <signer>, not the approver <email>` (`by = "signature"`).

Under `cctao check --base`, an exception that is not verified silences nothing, and is listed as `unverified`
([`OUTPUT.md`](OUTPUT.md#cctao-check-as-text)). Under `cctao rules --loosened`, its entry carries the verdict as
`approval` ([`OUTPUT.md`](OUTPUT.md#cctao-rules---loosened)).

**What a change loosened.** `cctao rules --loosened --base <rev>` lists what a change loosened since that commit, each
with the commit that made it: a rule gone or not applicable, a severity lowered (`error` to `warning` or `watch`, or
`warning` to `watch`), paths or kits narrowed, excludes or outside kits widened, an exception added or its date moved
later, a baseline set dropped or taken at an older version. And, each for a rule in force at the base and still in
force now:

- `threshold_raised`: one of `max_complexity`, `max_lines`, `max_nesting`, `max_ratio` or `floor` is higher;
- `allow_added`: a lint was added to a clippy rule's `params.allow`; `after` is the lint;
- `params_changed`: any other change to `params`, a threshold removed included;
- `check_changed`, `engine_changed`, `config_changed`: the rule's `check`, `engine` or `config` differs;
- `check_file_changed`, `config_file_changed`: the bytes of the file the rule's `check` (an ast-grep rule's own YAML)
  or `config` names changed, the path unchanged; `after` is the path;
- `kind_to_security`: `kind` moved from `quality` to `security`;
- `only_with_base_added`: `only_with_base` moved from false to true.

After the rules: `kit_changed` (a kit's `paths` differ; `about` is the kit) and `approvals_weakened` (the base's
`[approvals]` is gone, or `by` moved from `signature` to `author`). Not listed: a change to a rule's `fix`, an
`owner`, or an exception's `reason` or `approved` alone. It exits 1 when there is a loosening
([`OUTPUT.md`](OUTPUT.md#cctao-rules---loosened)).

## Who owns a finding

Each finding carries an `owner` when the rule file gives one for its file:

1. Take the first kit in the file, in the order the kits are written, that holds the finding's file. If that kit
   has an `owner`, that is the owner.
2. Otherwise the owner is the top-level `owner`. This is also the answer when the first kit that holds the file
   has no owner of its own, even if a later kit that holds it has one.
3. With no top-level `owner` either, the finding has no owner.

A rule file with a `security` rule must have a top-level `owner`, so a security finding always names one.

## Problems

`cctao` checks the whole file before it runs anything, and reports every problem it finds at once, in file order:

```
/path/to/tao.toml:3:1  [[rule]] is missing `fix`  Add `fix = "..."` to this [[rule]].
/path/to/tao.toml:4:6  malformed id "No_None": an id is one or more of a-z, 0-9 and '-'  Write the id in lower-case letters, digits and dashes, e.g. "no-stored-bool".
/path/to/tao.toml:5:10  unknown engine "pylnit"  Use one of: clippy, swiftlint, ruff, ast-grep, ting, golangci-lint, pylint, clang-tidy, shellcheck, git, vulture, periphery, gitleaks, cargo-audit, eslint, mypy, pmd, detekt, rubocop, phpstan, dart, markdownlint, yamllint, actionlint, hadolint, vale, stylelint, sqlfluff, cargo-metadata, swift-package.
next: fix each problem listed for /path/to/tao.toml
```

Each line is `file:line:col`, what is wrong, and what to write instead. With any problem, no engine runs and the
exit code is 2. `cctao rules` reports the same problems, so it is the quick way to check a rule file.

What is checked:

- the TOML syntax (a syntax error is reported alone, since nothing after it can be read);
- unknown keys at the top level, in a kit, in a rule, in an override and in an exception;
- `version` missing or not `1`;
- a value of the wrong type, such as `paths` that is not a list of strings or `params` that is not a table;
- a rule missing `id`, `engine`, `check` or `fix`;
- an `id` that is malformed, used twice, or starts with `tm-`;
- a `baseline` entry and an `[[override]]`, as listed under
  [Problems of `baseline` and `[[override]]`](#problems-of-baseline-and-override);
- an `engine`, `kind` or `severity` that is not one of the names above;
- a glob that does not compile: the problem names the table it is in and the glob, as
  `rule "<id>": bad glob "<glob>": <reason>`, with `kit "<name>"` or `[[override]] for "<rule>"` in place of
  `rule "<id>"`;
- a kit named in `kits` or `outside_kits` that is not defined under `[kits]`;
- a `security` rule in a file with no top-level `owner`;
- a `check`, `config` or `params.allow` value that begins with `-`, since it would reach the engine as an option;
- an exception missing `rule`, `path`, `reason` or `approved`, naming a rule that is neither in the file nor in a
  taken set, with an empty `what`, or with an `expires` that is not a real date (`` `expires` must be a real date
  written YYYY-MM-DD, not "<text>" ``);
- an exception missing `expires`, reported at its `[[exception]]` line as `` [[exception]] is missing `expires` ``,
  with the fix ``Add `expires = "YYYY-MM-DD"`, the exception's last day (UTC), to this [[exception]].``;
- an `[approvals]` that is not a table, has a key other than `by`, lacks `by`, or whose `by` is another word
  (`[approvals] by "<word>" is neither "author" nor "signature"`, fix `Write by = "author" or by = "signature".`);
- with `[approvals]`, an exception whose `approved` names no email (see [Approvals](#approvals-approvals));
- a rule file that cannot be read, reported at line 0, column 0.
