# SPEC platforms: macOS, Linux, Windows (2026-12-01)

Governed by: CHARTER-tao, "What it needs" (git and the linters its rules name, on macOS, Linux or Windows; Bob,
2026-12-01: all three are required), and milestone tao 10 (Bob, 2026-12-01: install works on Windows as
`cctao.exe`, then v0.7.0). Bob, 2026-12-10 (ADR 0032, through creator #6519: "Run the test suite on Linux and
Windows (gammaAI) so the README's platform line can drop 'macOS today'"): the whole suite runs on Linux and on Windows
(gammaAI); see "Run on Linux and Windows" below. Before it, Bob, 2026-12-03: no Windows or Linux proof run; the code is
portable by design, and nothing blocks on proving it. That replaces the proof runs asked for before it: PLAN-finish-tao
step 3's "real Windows run", milestone tao 10's whole suite run on Windows and on Linux (2026-12-01), and the GitHub
Actions run that was to make it (2026-12-02). ADRs 0010, 0019 and 0025 record why. Where another spec does something
different on Windows, that spec says so too and names this one. Bob, 2026-12-23 (through creator #13700, #13702 and
#13696; ADR 0087): "macOS targets Apple Silicon arm64 only ... Local verified builds govern internal use. No external
release." See "Targets" and "Release" below.

## Targets
- **macOS is Apple Silicon only:** `aarch64-apple-darwin`. Intel Macs (`x86_64-apple-darwin`) are not supported. No
  release builds, checks, notarizes or retries for them, and a release carries no `macos-x86_64` archive.
- **install.sh refuses an Intel Mac** for every version, `CCTAO_VERSION` included, before it downloads anything. It
  exits non-zero with a line that says Intel Macs are not supported and that cctao runs on Apple Silicon Macs.
- **Releases already published keep their assets and tags.** The Intel archives up to v1.1.1 stay on their release
  pages, and nothing rewrites those releases.
- **Linux and Windows are unchanged:** `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
  `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`, as release.yml builds them.

## Portable by design, run on the Mac
Bob, 2026-12-03: "it is possible to write code that works on Windows without a Windows box ... design good code,
design good tests, be smart and the code will work." cctao is written to run on macOS, Linux and Windows, and the
whole suite runs on this Mac. No run on Windows or Linux is made or waited for.

| Platform | At the commit | Where |
|---|---|---|
| macOS | the whole suite passes; `make accept` is green | this Mac |
| Windows | the workspace and every test target type-check | `make check-cross` on this Mac |
| Linux | the workspace and every test target type-check | `make check-cross` on this Mac |

- **The whole suite** is the three groups, unit, integration and validation, every test target of every crate, as
  `scripts/test_one.sh` defines them.
- **Portable by design.** Code calls nothing Unix-only without its Windows form beside it, and a test is written to
  pass on each platform (Gates, below).
- **`make check-cross`** type-checks the workspace and every test target for `x86_64-pc-windows-msvc` and
  `x86_64-unknown-linux-gnu` from this Mac, so code and tests behind `cfg(windows)` or `cfg(unix)` are compiled for
  the platform they serve. It runs nothing and proves no behaviour.
- **Run on Linux and Windows** (ADR 0032, replacing "no Windows or Linux run"): the whole suite runs on Windows on
  gammaAI and on Linux, at the commit a release is cut from, with the engines installed there. A test that fails there
  is a failing test like any other, sent to the lane that owns it. The release's platform line names a platform as
  tested only once its run at that commit passed. Where the runs happen and how is set up by creator.
- **Engines.** The engines a test runs are installed on the machine that runs it. An engine that publishes no release
  for a platform is the one engine reason a test may stay off that platform, and its gate names the engine.
- **The proof machine** is this Mac. An engine's tested lines are proven on it (SPEC-accept, WO-orc-accept-versions).
- **`make accept`** is the Mac's check (SPEC-accept). It makes no Windows or Linux run.

## Gates
- A test or a code path kept off a platform carries its `cfg(unix)`, `cfg(windows)`, `cfg(not(..))` or
  `cfg(target_os = ..)`, with no comment (global rule 15). The reason is in the crate's CONDITIONS.md line for that
  test or function, which names the platform it is kept off. The squash that keeps one lists it, file:line and
  reason, and Kong reads that list (PLAN-finish-tao step 3).
- An acceptance case (a case `checks.txt` lists) kept off a platform is still built there. The gate holds its body,
  and on that platform the case writes only its part, `Result: OFF <platform> (<why>)`, with the same reason as the
  gate's comment (SPEC-accept).
- A reason names what the platform lacks and the test or code needs: a Unix file mode or exec bit; a symbolic link
  (Windows makes one only in Developer Mode or with admin rights); a path that is not Unicode; an engine with no
  release for the platform. "It fails on Windows" is not a reason.
- Code that does one job in a different way on each platform (a `cfg(unix)` form and a `cfg(windows)` form) is not a
  gate. It is the platform's form, and each form has its own tests, written to run on its platform. The Mac runs the
  unix form's; `make check-cross` compiles the Windows form's.

## The home folder
- macOS and Linux: `HOME`, as before. Windows: `USERPROFILE`. `HOME` is not read on Windows.
- Where another spec says HOME, `$HOME` or `~` for a place cctao reads or writes (SPEC-cli WO-cli-4 and WO-cli-5,
  SPEC-savings, cargo-audit's advisory database in ENGINES.md), it means this folder. The rules for HOME hold for it
  unchanged:
  - unset or empty: `cctao check` reads and writes nothing there, and install and uninstall stop with exit 2. So do
    `cctao import ruff` and `cctao import ruff --restore`, with `HOME is not set: the import record cannot be
    written`, since uninstall restores from that record (SPEC-engine-settings). `--dry-run` runs: it reads and
    writes nothing there (ADR 0143);
  - not absolute: install and uninstall stop with exit 2. So do `cctao stats` and `cctao state` (`off` and `on`
    included), with the why `HOME is not absolute (<value>)` and the fix to set it to an absolute folder (ADR 0140).
    So do `cctao import ruff` and `cctao import ruff --restore`, with the same why and fix; `--dry-run` runs, as
    when it is unset (ADR 0143).
    `cctao check` reads and writes nothing there, as when it is unset, and says so once on stderr, `cctao: HOME is
    not absolute (<value>), so nothing is kept for this run`; its findings and exit code are unchanged (ADR 0140).
    On Windows each message names USERPROFILE.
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
- **cargo-audit's advisory database, in tests.** No test fetches it, and no test reads the real home folder's copy.
  - **engines' integration tests build the database they need.** Each one writes, in its own throwaway home, a
    minimal advisory database holding only the advisories its cases assert (the smallvec cases need
    `crates/smallvec/RUSTSEC-2021-0003.md`), in the form cargo-audit reads, and points cargo-audit at it through
    that home's `CARGO_HOME`. They run offline and depend on no variable the suite's runner sets.
  - **Validation reads the real database.** cli's validation case and `make accept`'s cargo-audit check take its
    folder from `TAO_TEST_ADVISORY_DB`, which whoever runs them sets. On the Mac it names a fetched copy. Only these
    read the variable; cctao never does.
  - With the variable unset, a validation case that needs the database fails, naming the variable. It never passes
    on a not-available answer. The case that has no database needs none.
  - With the variable naming a folder that holds no database, the acceptance check is NOT RUN, with cctao's
    reason: `make accept` exits 3 on it.

## Names and folders
The program is `cctao` on every platform. On Windows its file is `cctao.exe`, which Windows starts by the name
`cctao`. Help, messages and `--version` (`cctao <version> (<commit>)`) say `cctao` on every platform. There is no
second name and no link on any platform. The folders are the same under the home folder on every platform:

| What | macOS, Linux | Windows |
|---|---|---|
| the binary install places | `~/.local/bin/cctao` | `%USERPROFILE%\.local\bin\cctao.exe` |
| home config (SPEC-cli, Home config) | `~/.code-chi/cctao.toml` | `%USERPROFILE%\.code-chi\cctao.toml` |
| legacy config, only if the first is absent | `~/.config/cctao/config.toml` | `%USERPROFILE%\.config\cctao\config.toml` |
| state: the install record, the savings log, the telemetry files, each session's keys | `~/.local/state/cctao/` | `%USERPROFILE%\.local\state\cctao\` |
| a harness's skill | `~/.claude/skills/cctao/SKILL.md`, and the same under `.codex` and `.grok` (ADR 0039, not built yet; `.cursor` until then) | `%USERPROFILE%\.claude\skills\cctao\SKILL.md`, and the same under `.codex` and `.grok` (`.cursor` until then) |

`cctao config relocate` requires a set, absolute home on every platform. Otherwise it exits 2 before looking up
any file. It uses the two config paths above, not the repository, `XDG_CONFIG_HOME` or `APPDATA`.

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
6. **Path separators** (ADR 0075): on Windows an engine is given native paths (`\`), on its command line and in any
   configuration cctao writes for it. The rule file's globs (`paths`, `exclude`, a kit's `paths`) stay
   `/`-separated, as written. A finding's path keeps the `/` form of a relative path (`RelPath`) on every platform,
   so a report, an exception's `path` and a `--base` comparison read the same on every machine.

## Release
- v0.7.0 is cut from a develop commit at which the whole suite passes on this Mac, `make accept` is green there and
  `make check-cross` is clean. Its record names the commit and the `make accept` report. A later release is cut the
  same way. No release waits for a Windows or Linux run.
- **Internal use comes from a locally verified build** (Bob, 2026-12-23). A release is verified for internal use
  when, on this Mac, all of these hold at its tagged revision:
  - the binary is built from that revision;
  - `make accept` is green on that tree, and the make tests that apply to the change pass there;
  - the built `cctao --version` names the release's version and that revision (`cctao <version> (<commit>)`).
  The build installed for internal use is that verified one. A report of the release gives the local version, the
  evidence and the installed revision on their own, apart from any public asset.
- **GitHub publication waits for Bob.** No release page, public asset or GitHub run is required for a release to be
  used internally, and none is retried until Bob says so. No external release or rollout is made of a build that was
  not verified as above.
- The README's platform text says what was run at the released commit: the whole suite on macOS, and that Windows
  and Linux are written for but not tested by a run. It claims no run that was not made and carries no badge for one.
  It and install.sh claim no public asset that is not published, and name macOS as Apple Silicon only (Targets).
  That text is the Backporter's.

## Tests
- The tests are written to pass on all three platforms. They run on this Mac, and `make check-cross` compiles them
  for Windows and Linux. A gate kept is listed with its reason, as above.
- Validation, on Windows and on unix:
  - install into a temporary home folder places the binary (`.local\bin\cctao.exe` on Windows);
  - `cctao --version` run by the bare name through that folder on PATH answers;
  - uninstall run by the placed file leaves nothing at its path and no record.
- ZUT, given values: the home folder from the platform's variable (set, unset, empty, relative); the PATH note's
  match on Windows (case, a trailing separator).

## Done (milestone tao 10)
- At one develop commit:
  - the whole suite passes on this Mac and `make accept` is green there;
  - `make check-cross` is clean;
  - every gate left is listed with its reason;
  - the Windows forms this spec names are built, each with its tests (install and uninstall's validation test among
    them).
- Then v0.7.0 is tagged and released from that commit, and creator is told.
