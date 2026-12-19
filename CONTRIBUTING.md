# Contributing to Code Chi Tao

Thank you for your interest in Tao. This document explains how to contribute.

The short version: open an issue to report a problem or propose an idea, or open a pull request with a change and
its tests.

> **License:** Tao is MIT licensed ([`LICENSE`](LICENSE)).

---

## Issues: tell us what you know

If a rule reported something it should not have, missed something it should have caught, or said "clean" when an
engine did not run, open an issue and tell us. You do not need a fix in hand.

A good issue has:

- the output of `cctao --version`, and the version of the engine involved;
- the smallest `tao.toml` and input file that show it;
- what `cctao check --json` printed, and its exit code;
- what you expected.

A document that disagrees with the program is a bug too. Say which page and which command.

Do not put a security problem in a public issue. See [Reporting security issues](#reporting-security-issues).

---

## Pull requests

Keep a change focused, include its tests, and say what it does and why. For a large change, open an issue first to
check the direction.

How the code moves is worth knowing before you start. `main` holds the releases, one commit for each version, and
every tag names a commit on it. Day-to-day work lands on `develop`, which moves fast and promises nothing. A pull
request is taken as a patch: the maintainers carry an accepted change into `develop`, and it reaches `main` with
the next release.

### Build and test

You need git, a current stable Rust toolchain with cargo, `make` and a POSIX `sh`. The workspace sets no minimum
Rust version.

```
make check                             # cargo check, the whole workspace, every target
make test                              # the unit tests of every crate
make test-one DIR=crates/<crate>       # the unit tests of one crate
make test GROUP=integration            # the tests that touch the disk, git or a real engine
make test GROUP=validation             # the tests of the built binary
make accept                            # the acceptance checks, with a report
```

`GROUP` is `unit` (the default), `integration` or `validation`, and works with `test-one` as well.
`CARGO_TEST_ARGS=<name>` passes a test name filter. `make accept` needs clippy, SwiftLint, ruff, ast-grep,
ShellCheck, golangci-lint (with go), pylint, clang-tidy, vulture, Periphery, gitleaks, cargo-audit, ESLint, mypy,
PMD, detekt, RuboCop, PHPStan (with php), dart, actionlint, sqlfluff, hadolint, yamllint, Vale, stylelint and
markdownlint-cli2 installed, and `node` for ESLint, stylelint and markdownlint-cli2; for Periphery,
Apple's `swift` at `/usr/bin/swift`; and for cargo-audit, its advisory database already fetched (`cargo audit
update-db`, run yourself beforehand: the check runs cargo-audit with `--no-fetch` and never fetches it). The tests and
the check read the database from `TAO_TEST_ADVISORY_DB`, which the Makefile sets to `~/.cargo/advisory-db` unless you
name another; `cctao` itself never reads that variable. When it is unset, a test that needs the database fails and
names it. A check whose engine or database is missing does not run, and the
report says so. The integration tests of the `engines` crate run those engines for real.

`make accept` makes no Windows or Linux run, and no GitHub Actions workflow runs the suite. The code is written to
be portable by design: no Unix-only call without its Windows form. `scripts/ci_suite.sh` is the whole suite's one
command line (the unit, integration and validation groups, as `scripts/test_one.sh` defines them).

`make windows-run` and `make linux-run` (with `COMMIT=<commit>`, default `develop`) still run the same suite on a
machine you reach with `ssh` (`WINDOWS_HOST`, `LINUX_HOST`; `scripts/windows_run.sh` and `scripts/linux_run.sh` say
what each needs). They are extra checks; nothing waits for them.

`make accept` writes its report to `target/accept-report.md`. It fails with the test run's exit code when a check
fails, and exits 3 when a check does not run.

Start with the smallest test that proves your change, then widen.

### The layout

One binary, built from a Cargo workspace of nine crates. A crate depends only on the crates below it.

```
cli       the binary: the commands, the output, the exit codes
 ├── report       the report and its counts; new findings only, against a base commit
 ├── engines      one adapter per engine: run it, read its output into findings
 ├── rules        the rule file: read it, check it, scope, exceptions; the rule and finding types
 └── procio       starts the programs Tao runs
      └── ports   the interfaces to the outside: processes, git, files, the clock
host         files and the clock, behind ports: temporary paths, opening a file without following a link
repo-git     the git interface of ports, answered by ccvcslib
ports-fakes  a stand-in for each interface of ports, and the contract tests every implementation passes
```

A crate states its kind in its `Cargo.toml` (`[package.metadata.tao] kind`): `rules` is pure, `report` is logic,
`ports` is an interface, and `procio`, `host`, `repo-git` and `ports-fakes` are implementations.
`ports` and `rules` depend on no other crate here. `procio`, `host` and `repo-git` depend on `ports`, and use
`ports-fakes` only in their tests. `engines` depends on `procio` and `rules`. `report` depends on `rules`, and on
`procio` only in its tests. `cli` depends on `report`, `engines`, `rules` and `procio`; it does not use `host` or
`repo-git` yet. `engines`, `report`, `cli` and `repo-git` also depend on `ccvcslib`, the Code Chi version-control
library, from outside the workspace and pinned at its tag v0.6.2 in the workspace's `Cargo.toml`: every question
Tao asks git about a repository goes through it, `cctao baseline test`'s case repositories included.

### What a change must keep

These hold today, and a pull request that breaks one will be asked to change.

1. **Rules, not parsers.** Tao parses no source code. A new check is a rule on an engine. A new language is a
   new engine adapter.
2. **Engines are programs.** No engine is linked. In this repository every program is started by `procio` and
   nowhere else; the git questions go through `ccvcslib`, which starts git itself. The repository's own
   `tao.toml` checks this repository's part: run `cctao check` in your checkout.
3. **"Not available" is never "clean".** A rule that could not be run says so. So does an engine that ran and gave
   no answer that can be read, and so does a rule whose `check` cannot be matched back to the engine's findings: it
   fails, it does not report nothing.
4. **A rule's value is never an engine option.** A value from the rule file reaches an engine joined to its flag
   (`--select=<check>`), and an ast-grep rule file is read only from inside the rule file's folder.
5. **It checks and reports.** No code path edits the code under check, and none decides what a finding blocks.
6. **The rule file is the only home** of a rule and of an exception. Nothing is read from a comment in the code.
7. **Useful alone.** No service and nothing needed beyond git and the engines the rules name. It reads two
   environment variables of its own besides `HOME`, `CCTAO_SESSION` (and `CODETEAM_SESSION`, its older name) and
   `CCTAO_TOKENS_SAVED`, and only to count tokens saved once per session and to switch the tokens-saved line: a check
   gives the same findings and the same exit code with or without them.
8. **The output is a contract.** The fields of a finding, the JSON keys, the text lines, the exit codes and their
   order are what callers build on. A change to any of them is a breaking change: say so, and update
   [`docs/reference/OUTPUT.md`](docs/reference/OUTPUT.md) and [`CHANGELOG.md`](CHANGELOG.md) in the same pull
   request.

### How the code is written

- **Small files.** One public item per file, named for it, with its tests in a sibling `<name>_tests.rs`.
- **No new comments.** The repository's own `tao.toml` takes `standard@3` and `house@2`, and `standard@3`'s comment
  rules report a comment a change adds (`cctao check --base develop` shows them). Say what a reader needs in a
  test, the pull request or the page that documents the behaviour.
- **Pure where it can be.** A command line is built by a function that runs nothing; an engine's output is read by a
  function that is given the bytes. The functions that touch the disk or start a program are few and thin.

### How the tests are grouped

- **Unit** tests are given an engine's output; they do not run the engine, git or any other program. The captured
  output lives in `crates/engines/src/<engine>/fixtures/`.
- **Integration** tests run the real thing on files the test makes: git on a throwaway repository it removes, an
  engine on a temporary file. They never touch a repository that was there before the test. They live in a crate's
  `tests/` folder and in the `integration` modules inside its `src/`.
- **Validation** tests run the built binary. The acceptance checks are among them, in `crates/cli/tests/validation/`.

No test reaches the network.

### Adding an engine

An engine adapter is a folder in `crates/engines/src/` that holds its entry: one `static` `Entry` describing the
engine as data (its program, how a rule's check reaches it, how its version is read, its reader and its flow;
`crates/engines/src/entry/entry.rs` says what each field holds). To add one:

1. Add the engine to `Engine` in `crates/rules/src/types/engine.rs`, to `Engine::from_name` beside it
   (`engine_from_name.rs`), to `Engine::name` (`engine_name.rs`), and to `Engine::ALL` (`engine_all.rs`), from
   which the "unknown engine" problem builds its list of the engines a rule file may name.
2. Write the adapter folder: the entry, its reader of the engine's output, captured output of the real engine as
   fixtures, and unit tests for the entry and the reader. The entry's `program` is what the check runs, and its
   `needs` lists every program it must find to be available, checked in order (clippy needs `cargo-clippy` and
   `clippy-driver`).
3. Add its arm to `entry_of`'s match in `crates/engines/src/internal/entry_of.rs`.
4. Add an integration test that runs the real engine on a file the test makes.
5. Document it in [`docs/reference/ENGINES.md`](docs/reference/ENGINES.md) (its row in each table under "The engines at
   a glance", and its tested line).

### Documents

A change that alters what a command, a flag, a rule-file key or the output does changes its document in the same
pull request. Every statement in `README.md` and `docs/reference/` is meant to be checkable against the code.

---

## Reporting security issues

**Do not report security-sensitive issues in public.**

Tao runs other programs with the privileges of the person who starts it. A security problem disclosed in a
public issue is disclosed to everyone before it can be fixed.

> **Security contact:** report privately through GitHub's
> [Report a vulnerability](https://github.com/codedaptive/tao/security/advisories/new) form, or email
> <security@codedaptive.com>. See [`SECURITY.md`](SECURITY.md) for the full policy, including what is and is not a
> vulnerability in a tool whose job is to run linters.

---

## A note on conduct

Engage in good faith, assume good faith in others, and keep discussion focused on the work. That covers it.
