# SPEC platforms: macOS, Linux, Windows (2026-12-01)

Governed by: CHARTER-tao, "What it needs" (git and the linters its rules name, on macOS, Linux or Windows; Bob,
2026-12-01: all three are required), PLAN-finish-tao step 3 ("a real Windows run"), and milestone tao 10 (Bob,
2026-12-01: install works on Windows as `cctao.exe`, the tests gated off Windows run there, the whole suite passes
on Windows and on Linux, then v0.7.0; Bob, 2026-12-02: the Windows and Linux proofs come from GitHub Actions, and
nothing waits for gammaAI). ADRs 0010 and 0019 record why. Where another spec does something different on Windows,
that spec says so too and names this one.

## Where each platform is proven
The proof is the run of the repository's GitHub Actions workflow (`.github/workflows/ci.yml`) at the commit, one job
per platform, with `make accept` on the Mac beside it.

| Platform | Proof at the commit | Where |
|---|---|---|
| macOS | the whole suite passes; `make accept` is green | the `macos-latest` runner; `make accept` on this Mac |
| Windows | the whole suite passes | the `windows-latest` runner |
| Linux | the whole suite passes | the `ubuntu-latest` runner |

- **The whole suite** is the three groups, unit, integration and validation, every test target of every crate, as
  `scripts/test_one.sh` defines them. On the runners the validation group runs as on the Mac, without the acceptance
  report.
- **A check NOT RUN fails the run on a runner.** On the Mac, `make accept` shows a check that could not run and exits
  3 (SPEC-accept). On a runner no report is written. A check that records NOT RUN and returns would read as a pass
  there, and NOT RUN is never a pass. The workflow installs every engine the suite runs (Engines, below), so a
  NOT RUN on a runner means a missing engine or database, and the job fails, naming the check and its why.
  - On a runner each acceptance case writes its part, as under `make accept` (SPEC-accept). The job fails on a
    case of `checks.txt` with no part, as on a NOT RUN.
  - A case gated off the platform writes its part as `Result: OFF <platform> (<why>)`, with the gate's reason. It
    is not a NOT RUN, and the job lists it.
- **The workflow** runs the whole suite on the three runners on every push to `develop` and to `main`. It also runs
  on a push to a `ci/<name>` branch, a trial run of work not yet landed, and when started by hand. Its run at a
  commit is read with `gh run list` and `gh run view`. A run that has not finished, or a job that did not run, proves
  nothing. The README's badge rests on this run. The workflow is the orchestrator's, as the `Makefile` and
  `scripts/` are.
- **Engines.** The engines a test runs are installed on the machine that runs it; on a runner, the workflow installs
  them. An engine that publishes no release for a platform is the one engine reason a test may stay off that
  platform, and its gate names the engine.
- **The workflow installs each engine at a pinned version in one of its tested lines** (SPEC-engines-common, Tested
  versions only), never "latest" or "stable". A version outside the lines makes the engine's rules not available, and
  its examples then fail (SPEC-accept). The Rust toolchain is pinned the same way, because clippy's line is the
  toolchain's minor version. The workflow names each version it installs, so the run shows which line it proved.
- **The proof machines** are the three runners and this Mac. An engine's tested lines are proven on them
  (SPEC-accept, WO-orc-accept-versions).
- **`make accept`** is the Mac's check (SPEC-accept). It makes no Windows or Linux run.
- **Extra checks.** The whole suite also runs on machines the team owns: Windows and Linux under WSL on gammaAI,
  each run alone (`make windows-run`, `make linux-run`), and the Linux VM on omega. Nothing waits for them, and none
  is a release gate. A test that fails on one is a failing test like any other, sent to the lane that owns it.
- Linux was proven by a type-check alone (`make check-cross`). From tao 10 it runs the whole suite.

## Gates
- A test or a code path kept off a platform carries its `cfg(unix)`, `cfg(windows)`, `cfg(not(..))` or
  `cfg(target_os = ..)` with one comment line giving the reason. The squash that keeps one lists it, file:line and
  reason, and Kong reads that list (PLAN-finish-tao step 3).
- An acceptance case (a case `checks.txt` lists) kept off a platform is still built there. The gate holds its body,
  and on that platform the case writes only its part, `Result: OFF <platform> (<why>)`, with the same reason as the
  gate's comment (SPEC-accept).
- A reason names what the platform lacks and the test or code needs: a Unix file mode or exec bit; a symbolic link
  (Windows makes one only in Developer Mode or with admin rights); a path that is not Unicode; an engine with no
  release for the platform. "It fails on Windows" is not a reason.
- Code that does one job in a different way on each platform (a `cfg(unix)` form and a `cfg(windows)` form) is not a
  gate. It is the platform's form, and both forms are tested on their platform.

## The home folder
- macOS and Linux: `HOME`, as before. Windows: `USERPROFILE`. `HOME` is not read on Windows.
- Where another spec says HOME, `$HOME` or `~` for a place cctao reads or writes (SPEC-cli WO-cli-4 and WO-cli-5,
  SPEC-savings, cargo-audit's advisory database in ENGINES.md), it means this folder. The rules for HOME hold for it
  unchanged:
  - unset or empty: `cctao check` reads and writes nothing there, and install and uninstall stop with exit 2;
  - not absolute: install and uninstall stop with exit 2.
- Messages name the variable read: on Windows, `USERPROFILE is not set`, with the fix to set USERPROFILE. With
  neither `CARGO_HOME` nor `USERPROFILE` set, cargo-audit's reason reads `no advisory database: neither CARGO_HOME nor
  USERPROFILE is set`.
- A test that runs cctao sets this variable to a folder it made: HOME on unix, USERPROFILE on Windows. So no test
  reads or writes the real one.
  - On Windows it also sets `APPDATA` and `LOCALAPPDATA` to folders under that one, since a program keeps a user's
    settings and data there.
  - The temporary folder (`TMPDIR` on unix; `TEMP` and `TMP` on Windows) and the machine-wide variables of a Windows
    session (`windir`, `ProgramFiles` and the like) come unchanged from the environment the suite runs in, when it
    has them. The temporary folder is scratch space, not the home folder: the test makes its home folder in it.
- **cargo-audit's advisory database, in tests.** The database is an engine's data, which a test cannot make and
  must not fetch. So a test that needs it takes its folder from `TAO_TEST_ADVISORY_DB`, which whoever runs the suite
  sets. The workflow sets it on each runner to a database it fetched while setting up, and on the Mac it names a
  fetched copy. Only tests and `make accept`'s cargo-audit check read the variable; cctao never does.
  - No test finds the database through the home folder.
  - With the variable unset, a test that needs the database fails, naming the variable; it never passes on a
    not-available answer. The case that has no database needs none.
  - With the variable naming a folder that holds no database, the acceptance check is NOT RUN, with cctao's
    reason: `make accept` exits 3 on it, and on a runner the job fails (above).

## Names and folders
The program is `cctao` on every platform. On Windows its file is `cctao.exe`, which Windows starts by the name
`cctao`. Help, messages and `--version` (`cctao <version> (<commit>)`) say `cctao` on every platform. There is no
second name and no link on any platform. The folders are the same under the home folder on every platform:

| What | macOS, Linux | Windows |
|---|---|---|
| the binary install places | `~/.local/bin/cctao` | `%USERPROFILE%\.local\bin\cctao.exe` |
| config | `~/.config/cctao/config.toml` | `%USERPROFILE%\.config\cctao\config.toml` |
| state: the install record, the savings log, the telemetry files, each session's keys | `~/.local/state/cctao/` | `%USERPROFILE%\.local\state\cctao\` |
| a harness's skill | `~/.claude/skills/cctao/SKILL.md`, and the same under `.codex` and `.cursor` | `%USERPROFILE%\.claude\skills\cctao\SKILL.md`, and the same under `.codex` and `.cursor` |

The files in the state folder keep their names: `installed`, `savings.jsonl`, `telemetry/<root>.jsonl`,
`sessions/<session>.keys`.

## Install and uninstall on Windows (SPEC-cli WO-cli-4)
- **Placement** copies the running binary to `<home>\.local\bin\cctao.exe` through a temporary file beside it, as on
  unix. No file mode is set: Windows starts a program by its extension, and a new file takes its folder's access
  list.
- **Package-manager prefixes:** none is known on Windows. `/opt/homebrew` and `/usr/local` are unix folders.
  `--no-place` skips placement there as anywhere.
- **The placed binary itself:** running the placed `cctao.exe` copies nothing, as on unix. The running binary and the
  placed file are compared as files, whatever form of path names each; std's canonical form on Windows begins
  `\\?\`.
- **The PATH note:** the same line as on unix when `<home>\.local\bin` is not on PATH. An entry names that folder
  when it matches with ASCII case ignored and a trailing `\` or `/` dropped, as Windows compares folder names.
  Install never edits PATH, the registry or a shell profile, on any platform.
- **A placed `cctao.exe` that another cctao is running from** cannot be replaced on Windows. Install then fails as
  any failed write fails: it names the file, and the record is unchanged.
- **Uninstall** removes the placed `cctao.exe` even when it is the program running, which is the usual case, since
  `cctao uninstall` is found on PATH.
  - When Windows refuses to delete it because it is running, uninstall first renames it into the system's temporary
    folder (`std::env::temp_dir()`) as `cctao-uninstalled-<pid>-<n>.exe`. Windows renames a running program's file
    where it will not delete it. Then it goes on as on unix.
  - Its line for that file reads `moved <binary> to <temporary file>: Windows does not delete a running program;
    delete it once this run ends`.
  - When that rename fails too (the temporary folder on another drive), the removal has failed as any removal
    fails: the record stays, and the `next:` line says to run `cctao uninstall` from a copy of `cctao.exe` outside
    `<home>\.local\bin`.

## Other differences on Windows
Each is decided in the spec of the part that changes and listed here.
1. **Finding a program** (SPEC-procio): a bare name is tried with PATHEXT's extensions (`which`, `which_in`,
   `which_in_dir`), and the path found is spawned.
2. **sqlfluff's home** (WO-engines-sqlfluff; ENGINES.md, sqlfluff, "The environment"): cctao sets sqlfluff's `HOME`
   to the top of the repository, so the configs it reads from `~` are the repository's own. Python on Windows finds
   `~` from USERPROFILE, not HOME. So on Windows sqlfluff gets `USERPROFILE` set to the same folder as well, and still
   reads no config from the user's own home folder.
3. **The home folder**, above.
4. **A link under the home folder** (SPEC-cli WO-cli-5, "A link on Windows is any reparse point"; ADR 0018): where
   cctao refuses a symbolic link at a file or folder under the home folder, on Windows it refuses a reparse point of
   any tag, cloud-file placeholders included.
5. **A link in the repository** (SPEC-engines, the ast-grep check path; SPEC-engines-common, the ShellCheck file
   list; ADR 0021): where an engine adapter follows no link to a file in the repository, a link on Windows is a
   symbolic link or a junction, what std's `is_symlink` reports. A file or folder that is another kind of reparse
   point, such as a OneDrive file or a compressed one, is read as the file it is. This differs from item 4 on purpose.
   The home folder is where cctao keeps its own files, and refusing a file there only means something is not
   recorded. In the repository, refusing a file would fail a rule or leave a script unchecked.

## Release
- v0.7.0 is cut from a develop commit at which all three proofs pass. Its record names the commit, the Actions run
  that passed at it, by its id, and the `make accept` report. A later release is cut the same way.
- The README's badge and platform text list the platforms that passed at the released commit. That text is the
  Backporter's.
- This replaces SPEC-rename's Part 1 line that the Windows run is a convenience and not a release gate. That line
  governed the releases up to v0.6.0.

## Tests
- The existing tests run on all three platforms. A gate kept is listed with its reason, as above.
- Validation, on Windows and on unix:
  - install into a temporary home folder places the binary (`.local\bin\cctao.exe` on Windows);
  - `cctao --version` run by the bare name through that folder on PATH answers;
  - uninstall run by the placed file leaves nothing at its path and no record.
- ZUT, given values: the home folder from the platform's variable (set, unset, empty, relative); the PATH note's
  match on Windows (case, a trailing separator).

## Done (milestone tao 10)
- At one develop commit:
  - the Actions run passes on all three runners, so the whole suite passes on macOS, Windows and Linux;
  - `make accept` is green on the Mac;
  - every gate left is listed with its reason;
  - install and uninstall pass their Windows validation test.
- Then v0.7.0 is tagged and released from that commit, and creator is told.
