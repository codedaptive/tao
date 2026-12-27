# SPEC layers (2026-12-17)

Governed by: the fleet's house design rule (skill `house-design`, Bob 2026-12-13) and Bob's brief "Test clean-up,
every team" (`~/dev_docs/code-chi.ai/work/BRIEF-test-cleanup-every-team-2026-12-17.md`, Tao's first priority). The why is in
ADR 0052; for what a ZUT may use, ADR 0053; for the planned crates and the environment, ADR 0054; for what an
interface crate may hold beside its traits, ADR 0056; for an implementation over an external one, ADR 0057; for
which functions CONDITIONS.md lists, ADR 0058; for a condition no test can reach yet, ADR 0059; for program-path, ADR 0063;
for what ports promises, ADR 0078; for host's `is_reparse_point` and `Clock` for `&C`, ADR 0082.

Lanes:
- every lane: its crate's kind line, and its crate's `CONDITIONS.md`.
- cli: the layer check.
- orc: the docs.

## The kinds
Each workspace crate has exactly one kind, stated in its `Cargo.toml`:

```toml
[package.metadata.tao]
kind = "logic"
```

| Kind | What it holds | May depend on |
|---|---|---|
| `data` | plain types | nothing |
| `pure` | functions with nothing behind them, with the plain types they take | `data` |
| `interface` | traits, and the plain types they take and give, with those types' derived and standard trait impls (`Display`, `Error` and the like) and their constructors, and impls of its own traits for a reference that only pass each call on (`&C` for any `C` that has the trait); no other code | `data` |
| `logic` | the work; it reaches processes, git and files only through interfaces | `data`, `pure`, `interface` |
| `implementation` | the real adapters behind the interfaces | `data`, `pure`, `interface` |
| `program` | the binary; the one place implementations are joined to logic | every kind |

- **Which crates are judged:** the workspace's crates, and ccvcslib, which counts as an `implementation` (it runs
  git). No other external crate is judged.
- **Which dependencies:** normal dependencies. Dev and build dependencies are not judged. A test is judged by its
  level and by Jin's "test too deep" warning, and a build script serves its own crate.
- **An implementation and its interfaces:** an implementation may depend on any `interface` crate, not only the one
  it implements. The dependency graph cannot tell implementing a trait from using one, and an implementation that
  needs another interface takes it as a parameter. It never depends on logic or on another workspace implementation.
  It may depend on the external implementation it adapts: repo-git on ccvcslib. So in the layer check an
  implementation's dependency on ccvcslib is allowed, while logic's dependency on it is still a breach. repo-git
  also depends on ccvcslib-text, at ccvcslib's tag: pure text helpers such as `is_full_revision_id`, which repo-git
  calls instead of keeping a copy (house rule 1). It is an external crate other than ccvcslib, so the check does not
  judge it.
- **The environment is data:** logic and pure code read no environment variable. The program reads them and passes
  what logic needs as plain values. engines takes the variables its engines need as one plain value: a list of
  (name, value) pairs. cli fills it from each name engines lists (`READ_NAMES`), and from each variable whose name
  starts with a prefix engines lists (`READ_PREFIXES`, such as `HADOLINT_`). No port reads the environment (ADR
  0092). cli itself reads `PATH`, `PATHEXT`, `CCTAO_SESSION`, `CODETEAM_SESSION` and `CCTAO_TOKENS_SAVED`, each name
  matched without regard to case on Windows, as Windows matches variable names.

## Tao's crates
| Crate | Kind | Lane |
|---|---|---|
| rules | `pure`, with the data types its functions take | rules |
| program-path | `pure` | procio |
| ports | `interface` | procio |
| ports-fakes | `implementation` | procio |
| procio | `implementation` | procio |
| repo-git | `implementation` | procio |
| host | `implementation` | procio |
| engines | `logic` | engines |
| report | `logic` | report |
| cli | `program` | cli |

- **What the procio lane's crates hold:**
  - `program-path`: the rules for finding the program a command names, as pure functions on plain arguments (ADR
    0063): the PATH a command runs with, from the parent's PATH and the command's own env and env_remove; the names
    to try for a program; and the extensions PATHEXT gives. They read no environment variable: the caller passes
    the env pairs, the removed names and PATH and PATHEXT as `Option<&OsStr>`. It depends on nothing. procio,
    ports-fakes and cli's tests call it, so the fake finds a program exactly as procio does. PATHEXT's `cfg(windows)`
    gate is program-path's `pathext`: off Windows it gives no PATHEXT. It is also the home of the pure path-text
    helpers more than one crate needs (ADR 0076): `strip_verbatim_disk` (a Windows verbatim disk path `\\?\X:\...`
    read in plain `X:\...` form), `folder_marked` (true when a path ends in a separator or a `.` part),
    `separator_program` and `found` (the join of a program with a separator onto its folder, and the found-or-absent
    answer of SPEC-procio, How `run` finds the program), and `folded`. `folded` folds a path by its names alone, with
    no link resolved:
    - a `.` is dropped;
    - a `..` removes the name before it;
    - a `..` at a root is dropped;
    - a `..` with no name before it is kept, as at the start of a relative path or after a bare drive prefix such as
      `C:` with no root;
    - on Windows, a name shaped like a drive that ends up first once the `.` and `..` before it are gone, as in
      `./a:b.swift` or `dir/../a:/c`, folds to a drive path. No such file can exist there: Windows allows no `:` in a
      file name outside an alternate data stream.

    Each crate that keeps its own copy of one of them (engines' and cli's `strip_verbatim_disk`, engines' `folded`
    and ports-fakes' `without_dot_dot`) calls program-path's instead.
  - `ports`: the traits `Processes`, `Repo`, `Files` and `Clock`, with their plain types.
  - `ports-fakes`: an in-memory fake of each trait, and each trait's contract suite as a public generic test
    function. Its own tests run each suite on the fake. Each real implementation's tests run it on the real thing,
    as a dev dependency.
  - `procio`: `Processes` for real. It waits on a timeout through the `Clock` it is given, so the program passes it
    host's clock.
  - `repo-git`: `Repo` over ccvcslib. `Repo`'s top is git's answer as given; each caller shapes it to the form it
    needs.
  - `host`: `Files` and `Clock` on the machine's disk and clock (`Disk`, `SystemClock`). On Windows it also exports
    the two open flags its own opens use: `OPEN_REPARSE_POINT` (`FILE_FLAG_OPEN_REPARSE_POINT`, `0x0020_0000`), which
    opens a reparse point itself, and `BACKUP_SEMANTICS` (`FILE_FLAG_BACKUP_SEMANTICS`, `0x0200_0000`), which lets a
    folder be opened. On every platform it exports `is_reparse_point(attributes: u32) -> bool`, true when Windows
    file attributes carry `FILE_ATTRIBUTE_REPARSE_POINT` (`0x400`), whatever else is set. It is a pure bit test, so
    its ZUT runs everywhere, while its callers are Windows code: host's own opens and appends, and cli's looks under
    the home folder (ADR 0082). cli opens files under the home folder with std (SPEC-cli WO-cli-4, How cli writes a
    whole file) and uses these two flags and `is_reparse_point`, keeping no copy of any of them (house rule 1).
- **No breaches today:** the layer check's allowlist (`crates/cli/tests/world/layer_dependencies.rs`) is empty
  since engines' wave 3 (develop 0ab68980) took engines off procio and ccvcslib.
- rules reads no disk: it parses the text its callers read through `Files` (ADR 0074).
- **procio has no clock of its own** (set own-clock, develop cd11ef67): `procio::run(cmd, clock)` and
  `Procio<C: Clock>` take the `Clock` from their caller. The program passes host's `SystemClock`, and each test that
  calls `procio::run` passes it too, with host as a dev dependency. A caller that holds a clock it does not own lends
  a reference, which is a `Clock` (What ports promises, `Clock` for `&C`), so `Procio<&dyn Clock>` needs no wrapper.
- An `interface` crate depends on `data` alone, so the plain types its traits use live in it or in a `data` crate,
  never in another kind.

## What ports promises (ADR 0043, ADR 0078, ADR 0079, ADR 0080, ADR 0082)
Each trait's contract suite in ports-fakes holds every implementation and every fake to the promises below. A
refusal changes nothing on disk. The items named here are those added since ADR 0043; the older ones are promised by
their contract suites alone, and each gets its section here when a change touches it.

- **`Files::rename(from, to)`** moves the regular file at `from` to `to`, as one rename. A file at `to` is replaced,
  as `std::fs::rename` replaces it; callers that write through a temporary file rely on that. The moved file keeps its
  identity. On unix a link at `from` is moved as the link itself, never its target. It refuses, leaving `from` as it
  was:
  - `from` missing: `NotFound`; `from` a folder: `NotAFile`; `from` a file written as a folder (a trailing separator
    or `.` part): `NotAFolder`;
  - `to` a folder, or a link to one: `NotAFile`, and the link stays;
  - `to` written as a folder: `Exists` when a folder is there, `NotAFolder` when a file is, `NotFound` when nothing
    is;
  - `to`'s parent a file: `NotAFolder`; `to`'s parent missing: `NotFound`.
- **`Files::append(path, bytes)`** adds `bytes` at the end of the regular file at `path`, in one write, and makes the
  file when nothing is there. It never writes through a link, which the telemetry file and the savings log need
  (SPEC-cli, WO-cli-5, How; SPEC-savings, WO-cli-savings, The log):
  - a link at `path` is `Link`. On unix the file is opened with `O_NOFOLLOW` (and `O_NONBLOCK`, so a pipe cannot
    hold the open); on Windows with `FILE_FLAG_OPEN_REPARSE_POINT`, and a reparse point on the opened handle is
    `Link` too;
  - when nothing was there, the file is made only if it is still absent at the open: something made there in between
    is `Exists`;
  - the opened handle is refused when it is not a regular file (`NotAFile`: a folder, a pipe) or, on unix, when its
    identity is not that of the file looked at first (`Changed`);
  - `path` written as a folder: `Exists`, `NotAFolder` or `NotFound`, as for rename's `to`; `path`'s parent a file:
    `NotAFolder`; its parent missing: `NotFound`.

  The file keeps its identity. A write that fails part way gives the error; the bytes written before it stay.
- **`FileInfo.identity`** is `Option<(u64, u64)>`: on unix the device and inode of the entry the info is read from
  (`read_info` the target's, `read_link_info` the link's own). Two paths with equal identities name one file, as two
  hard links do; rename and append keep it. Off unix it is `None`, since stable std gives no file identity there
  (SPEC-cli, WO-cli-4: the state folder's folders are looked at first). A caller that compares identities makes no
  identity check when either side is `None`. The fake gives every entry `Some((0, n))` on every platform, with a new
  `n` when an entry is written again at its path.
- **`FileInfo.mode`** is `Option<u32>`: on unix the entry's permission bits, `st_mode & 0o777` (`read_info` the
  target's, `read_link_info` the link's own). Off unix it is `None`: no mode is set or kept there (SPEC-platforms,
  Install and uninstall on Windows). A caller that rewrites a file and keeps its mode passes this value back to
  `write_new_file`. The fake keeps the mode each entry was written with. It gives `Some(0o644)` to an entry written
  without one, and gives `Some` on every platform, as it does for identity.
- **`FileInfo.reparse_point`** is `bool` (ADR 0145). On Windows it is true when the entry's attributes carry
  `FILE_ATTRIBUTE_REPARSE_POINT` (host's `is_reparse_point`), whatever the tag: a symbolic link, a junction, a
  cloud-file placeholder or any other. `read_info` gives the target's, `read_link_info` the entry's own. Off Windows
  it is false. `kind` stays as std's file type gives it, so a caller that refuses every reparse point (SPEC-cli,
  A link on Windows is any reparse point) reads this field, not `kind`.
  - The fake marks an entry with `FakeFiles::with_reparse_point(path)`, and an unmarked entry gives false. It gives
    the field on every platform, so a caller's Windows refusal can be tested on any machine.
  - The mark belongs to the entry. It moves with the entry on a rename, and it is cleared when the entry is removed
    or replaced. A mark set before its entry exists is dropped when the entry is made, so a test marks an entry
    after making it.
  - The contract suite is `files_contract(reparse_real, make)`. `reparse_real` is true for the fake and
    `cfg!(windows)` for `Disk`. Its rows, through both reads, are a link, a dangling link, a folder link and a
    junction, which `read_link_info` gives as `reparse_real` and `read_info` as false (`NotFound` for the dangling
    link), and a file and a folder, which both reads give as false. A file reached through the folder link is false
    through `read_link_info`.
- **The reads that follow no link** each take `(folder, path)` and give `Result<Vec<u8>, FileError>`. Each opens
  `path` part by part from `folder` without following a link at any part below it (a link there is `Link`), and
  takes only a regular file (`NotAFile` otherwise). They differ only in the file's hard link count, read on the
  opened handle before and after the read:
  - **`Files::read_no_follow`** does not look at the count.
  - **`Files::read_single_link`** reads a count of 1. A count of 0 is `Changed` (the file was unlinked while
    opened), and a count above 1 is `HardLinked`.
  - **`Files::read_still_linked`** (ADR 0146; Orc-Tao #18406) reads a count of 1 or more. A count of 0 is
    `Changed`. engines reads an ast-grep rule YAML through it when `ast_grep_rule_hard_linked` is set (SPEC-engines,
    ast-grep check path). Disk shares the open and the count check with `read_single_link`.
  - The fake gives each read on every platform. The contract suite has rows for a file with one link, a file with two
    links and a link on the path, through each read that looks at the count. A file unlinked while open is proven
    for each implementation on its own (Orc-Tao #18445): the shared count check's unit test, Disk's test on real
    files and the fake's unit test. The contract has no hook in the middle of a read, and adding one only for a test
    would be the seam house rule 8 warns against.
- **`Files::write_new_file(dir, name, bytes, mode)`** takes `mode: Option<u32>`. It still makes `name` in `dir`
  only when nothing is there (`Exists` otherwise; nothing already there, a link included, is followed or
  overwritten).
  - With `None` the file gets the default create mode, which the umask narrows, as before.
  - With `Some(m)` on unix the file is created owner-only (create mode `0o600`) and set to exactly `0o600` through
    its handle before the first byte. After the last byte it is set to exactly `m` through that handle, before the
    call returns, so the umask never narrows `m` and the file is never wider than owner-only while it is written. Off
    unix `m` is not used.
  - When a write or a mode set fails after the create, the file it made is removed and the error is returned, so a
    partial file is never left.
- **`Repo::init(folder)`** makes the existing `folder` the top of a new git repository with no commit, through
  ccvcslib's `make_repository`, which runs no hook (SPEC-procio). On a folder that is already a repository's top it
  succeeds, and that repository's top and HEAD stay as they were. On a folder inside another repository it makes a
  nested repository, so the folder becomes its own top. A missing folder, or a file, is `NotAWorkingCopy`, and
  nothing is made.
- **`Repo::read_no_follow_at_revision(dir, revision, path)`** (ADR 0080) gives `Result<Option<Vec<u8>>, RepoError>`:
  the bytes of the file `revision` holds at `path`, a path from the top of the working copy with its folders
  separated by `/`, whatever folder of the working copy `dir` is (`file_bytes_at_revision` reads its path relative
  to `dir` instead). It is the base side of `Files::read_no_follow`, and follows no link:
  - `Some(bytes)` only when the entry at `path` is a file (git modes `100644` and `100755`);
  - `None` when `revision` holds nothing at `path`, or a link (`120000`, the link itself, never its target), a
    folder, or a nested repository (`160000`) there. A path that runs through a link is nothing, since git holds no
    entry under a link;
  - its errors are `file_bytes_at_revision`'s, for the same `dir` and `revision`.

  repo-git answers it through ccvcslib's `tree_entry` (question 46), which gives the entry's kind without following a
  link, and the entry's bytes. The fake records each entry's kind with its bytes, and its contract rows cover a
  file, an executable file, a link, a path under a link, a folder and a missing path. `file_bytes_at_revision`
  stays as it is for its other callers.

  Before it reads, repo-git probes that `revision` can be read in `dir`'s working copy (ADR 0139). For one
  `GitRepo`, after the probe succeeds once for a working-copy top and full revision id, later calls with that top
  and id do not run it again; a short id, or a probe that failed, probes again on every call. `init` through the
  same `GitRepo` forgets every working-copy top it kept. The memo lives as long as its `GitRepo`, so the program
  makes one `GitRepo` per command and lends it to every port set that command builds; it never keeps one for the
  life of the process.
- **`Clock` for `&C`** (ADR 0082): a reference to any `Clock` `C`, sized or not (so `&dyn Clock` too), is a `Clock`.
  Its `now`, `sleep` and `wall_secs` give exactly what `C`'s give, and it adds no state of its own. It is the
  forwarding impl the `interface` row allows, so no crate keeps a wrapper type of its own to lend a clock.

## The layer check (cli)
- **What it reads:** a test in cli runs `cargo metadata --format-version 1 --no-deps --offline` on the workspace and
  judges each normal dependency against the table above.
- **Each of these fails it:**
  - a crate with no kind: `<crate> states no kind in [package.metadata.tao]`;
  - a kind not in the table: `<crate> states an unknown kind "<word>"`;
  - a dependency the table refuses and the allowlist does not hold: `<crate> (<kind>) may not depend on <dependency>
    (<kind>)`;
  - an allowlist row that is no longer a breach: `allowlist row <crate> -> <dependency> is no longer a breach; remove
    it`.
- **The allowlist** is the test's own list of today's breaches. It only shrinks: a row comes off when its breach is
  gone, and no row is added.
- **Not engines' `layers` check:** that check (SPEC-scripted-checks, WO-engines-layers) is a product check that a
  repository's rule file sets up: a straight order of folders, with no kinds and no allowlist. It cannot say that
  logic and implementations may not depend on each other. This check is Tao's own structure test, so each judge
  answers its own question.
- **Tests:** a ZUT, `layer_judge`, given cargo metadata's JSON, with one case per failure above and per row of the
  table. A RIT, `layer_dependencies`, on the workspace with the allowlist.

## Tests per kind (house rules 5 to 7)
- A `data` or `pure` crate tests its functions directly.
- A `logic` crate's unit tests prove one level and use the interfaces' fakes.
- **What a ZUT may use from another crate** (rule 11: "it uses for real only pure code"):
  - plain types, their derived traits and their constructors, in the test's setup;
  - pure functions, whatever the kind of the crate they live in. Nothing sits below a pure function (house rule 3).
    A function is pure when it does no I/O, reads no clock or environment, and reaches no interface. A crate's kind
    says where side effects may live, not that each of its functions has one.
  - an interface, through that interface's fake.
- **A test is a ZIT when any of these holds:**
  - it runs code that does I/O or reads the clock or the environment: a process, git, the disk;
  - it reaches another crate's logic or implementation other than through an interface's fake;
  - it needs a stand-in for its own crate's code, such as one of cli's worlds. Rule 11: "A test that would need a
    fake of the zone's own code is not a ZUT: it is written as a ZIT, for real."
- **The level follows what the test runs.** A test whose path meets none of those is a ZUT, even when the function it
  calls would meet one on another path.
- **I/O kept off only by a parameter is a refactor candidate** (house rule 8). An example is cctao check's user
  config, savings and telemetry, which stay off disk in a test only because home is None. The I/O moves behind a
  seam in its crate's wave. The test's level follows the lines above.
- Each `interface` has one contract suite, run against each implementation and each fake.
- The program keeps the end-to-end suites (cli's `tests/world`, `tests/validation` and `tests/install`).
- No test outside the program's end-to-end suites is deeper than 3 links.

## Conditions
- Each crate keeps a `CONDITIONS.md` in its folder, as a zone doc, one of the markdown files the repository allows.
- It lists each public function with one line per condition the function must meet: each class of input, each
  boundary, each error. Each line names the test that checks it.
- **A public function** here is every function or method visible outside its own file (`pub`, `pub(crate)` or
  `pub(super)`): under the small-files charter, each file's one public symbol. A private helper inside a file is
  covered by the conditions of its file's function.
- **A public type** (a struct or enum) gets no lines of its own. Its public methods are public functions and get
  theirs. Where a spec gives
  its serialized form (a JSON shape, such as SPEC-report's), a test that pins that form checks the spec's promise, so
  it counts as checking a condition and is kept. Only the crate that owns the type pins its form. Any other crate
  takes the type's own serialization and pins only what it adds (house rule 5).
- A test that checks no condition is deleted. A condition that no test checks gets a test.
- **A condition no test can reach yet** is one that can only be reached through a seam the code lacks, such as an OS
  failure with nothing to inject it through. It keeps its line, marked `(no test: refactor candidate, <the seam it
  needs>)`. It is a refactor candidate (house rule 8), so the seam and its test are owed before the clean-up ends;
  the mark comes off when they land.
