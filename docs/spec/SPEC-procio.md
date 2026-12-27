# SPEC procio (2026-11-17)

Governed by: MISSION-temperare-2026-11-16.md (Layout: "the one place that runs another program"; Fixed inputs: engines run as programs, git for the base commit; What
it must match 1, 5, 8). procio is the only crate of this workspace that starts a process. Its normal dependencies are
ports and program-path (SPEC-layers); host and ports-fakes are dev-dependencies only. procio holds no policy: no
engine names, no rule ids, no decision about what an exit code means.

**Tao plan step 2:** every git question goes through ccvcslib (pinned at v0.6.2 since develop d932f45, at v0.5.0 from
develop 413e2b9, at v0.4.1 from develop acbec6c, and at v0.2.1 from develop fe769e0: git found once on absolute PATH entries and started by
that path; `make_repository`, `stage_all` and `commit_index` run no hook), which starts git itself. cli's baseline runner moved to it last (develop 7269194). `crates/procio/src/git`
and its tests (`tests/git.rs`, `tests/git_env.rs`) are deleted (WO-procio-18), and procio
keeps only the runner. The mission's Layout line no longer says "git included".

**Shared with Tensile** (the small-files charter's "When a second kit needs a function, it moves up a level instead
of being copied"): Tensile links procio for starting programs and does not copy it. Tensile keeps in its own crate
only what Tao has no use for: its log, the hang watch and stopping a process tree, so procio does not grow them.
procio's public API is therefore used outside this repository; a change to it is a change for Tensile too. Tensile
depends on procio unchanged, through a git dependency pinned to a `main` release tag (v0.2.0 at the time), so it
sees a procio change only when it moves its pin. Tensile's own requests reach procio as requests to this team.
WO-procio-18 removes procio's git exports (`added_lines`, `blob_at`, `git_cmd`, `rev_parse`, `toplevel`,
`tracked_files`, `untracked_files`, `GitError`, `Oid`); Tensile sees that when it moves its pin.

## WO-procio-1: the runner
- `Cmd`: program (name or path), args as a list, cwd, env to add, env names to remove, stdin bytes, optional
  timeout given by the caller (none by default). Never a shell.
- `run(&Cmd, &impl Clock) -> Result<Output, ProcError>`; `Output { code: Option<i32>, stdout: Vec<u8>, stderr:
  Vec<u8> }` (`code` None when killed by a signal). The caller gives the `Clock` that times a timeout, and procio
  owns none (SPEC-layers; set own-clock, develop cd11ef67). `Procio<C: Clock>`, procio's `Processes`, holds the
  clock it is given. Tensile sees the clock parameter when it moves its pin. Stdout and stderr captured in full,
  read concurrently so neither pipe blocks.
- A non-zero exit is an answer, not an error: linters exit non-zero when they find something.
- How `run` finds the program (WO-procio-11, develop 98f4f7a): a program name with no path
  separator is resolved once with `which_in` on the Cmd's effective PATH (the last `env` entry named PATH; else none
  when `env_remove` names PATH; else the process PATH; absolute entries only), and the found path is spawned, so the
  OS never searches PATH for it (Windows would search the working folder and append `.exe`). A bare name is resolved
  to a full path on the `Cmd`'s effective PATH (with PATHEXT's extensions on Windows), and only that path is spawned.
  A name not found is `NotFound` without a spawn on every platform (WO-procio-13, develop f7e397c). On unix argv[0]
  stays the name as given; elsewhere it is the full path found. A program with a separator is checked and spawned as
  an absolute path. A relative one (`./x`, `sub/x`) is joined onto the `Cmd`'s cwd, the folder the child starts in;
  a relative cwd, or none, is first joined onto cctao's own current folder. A path where nothing exists is `NotFound`
  without a spawn: its metadata read fails with NotFound or NotADirectory. A read that fails any other way (a folder
  cctao cannot read, say) shows nothing absent, so the path is spawned and its failure is `Spawn` with that error. A
  file there that is not executable, or a folder, is spawned and fails as `Spawn`, so an engine
  that is present but broken is never reported as "not available". On unix argv[0] stays the program as given. Errors carry `cmd.program`. The
  `Processes` contract suite holds a row for this, so the fake resolves a relative program the same way.
- `ProcError` (one type): `NotFound { program }` (a name in no absolute entry of the effective PATH, on Windows with
  none of the PATHEXT names either, or a path whose metadata read says NotFound or NotADirectory), `Spawn { program, io }`, `TimedOut { program,
  after }` (the child is killed and reaped). `NotFound` is distinct because engines turn it into "not available"
  (mission 5).
- `which(program) -> Option<PathBuf>`: the executable `program` names on the process PATH, absolute entries only;
  runs nothing. Empty and relative entries are skipped, since they resolve against a current directory and procio
  never resolves a program against one. It gives only a program it can confirm: a candidate whose metadata cannot be
  read (an entry cctao cannot read, say) is skipped like a missing one, and the search goes on. A search names no
  one file, so a candidate it cannot read is not a program found. A path given with a separator does name one file,
  which is why `run` spawns such a path on any read error but NotFound and NotADirectory (above). When no candidate is
  confirmed, the name is not found, so its engine is "not available", which is never clean. On Windows a bare name is tried in each entry with the extensions in this
  process's PATHEXT, in order (unset or listing none: `.COM;.EXE;.BAT;.CMD`). A name already ending in one of them,
  any case, is tried as given, and a name holding `:` finds nothing. Off Windows PATHEXT is not read. PATHEXT is
  cctao's own, not the `Cmd`'s; PATH is the `Cmd`'s effective PATH (`which_in`). Off unix any regular file counts as
  executable. A PATHEXT hit `run` cannot start (`.vbs`, `.js`, a 16-bit `.com`) fails as `Spawn`; `.bat` and `.cmd`
  start through Rust's batch handling, which refuses some arguments as `Spawn`.
- `which_in_dir(dir: &Path, name: &OsStr) -> Option<PathBuf>` (WO-procio-15, develop e9fcfa9; for engines' local
  ESLint, engines-eslint-pathext): the first executable regular file `name` names inside
  the absolute folder `dir`, trying the names `which` would try in one PATH entry (PATHEXT names on Windows, this
  process's own PATHEXT). `which_in` and `which_in_dir` share that one per-folder lookup (`first_in_dir`). None for a
  relative `dir`, an empty `name`, a `name` holding a path separator (each before any disk read), a missing `dir`, or
  a directory named `name`. Looks at files only; runs nothing.

## WO-procio-3: the timeout bounds the whole run
- `Cmd.timeout` bounds all of `run`: spawn, wait and draining both pipes. A grandchild holding stdout open cannot
  extend it.
- With a timeout, the child starts in its own process group; without one it stays in cctao's group, so Ctrl-C
  reaches it. Past the deadline: kill the group, stop waiting on the readers, return
  `TimedOut`; output read so far is dropped.
- With no timeout, `run` waits as long as the pipes stay open.
- **What procio does not bound or clean up** (ADR 0140), stated limits:
  - With no timeout, a process that keeps a pipe open keeps `run` waiting. A caller that runs a repository's program
    gives it a timeout where it needs a bound.
  - Output is captured in full, with no size limit. A limit added later is a setting the caller can change, and
    passing it is an error, never output cut short and read as a clean result.
  - A timed run that ends before its deadline leaves whatever its child started running: procio kills the group or
    job only past the deadline. A process that leaves the group (`setsid`) or breaks away from the job is not killed
    even then. procio promises no clean-up of either.
- **On Windows** (milestone tao 10, WO-procio-20; SPEC-platforms, ADR 0010) the tree is a job object, not a process
  group. A child with a timeout is spawned suspended, put in a new job object and only then resumed, so nothing it
  starts escapes the job. Past the deadline the job is terminated, which ends every process in it (each with exit
  code 1). If any of those three steps fails, the still-suspended child is killed and reaped, and the failure is
  `Spawn`: a timed child never runs outside its tree. Without a timeout no job is made, as no group is made on unix.
- **The kernel32 calls are written out by hand,** since procio depends on nothing (no `windows-sys`). They are
  crate-private `extern "system"` declarations in one `cfg(windows)` file, `src/win32.rs`, which holds all of
  procio's `unsafe` and gives the rest of the crate only safe `pub(crate)` functions.

## git (WO-procio-2, -4, -5, -12, -14): removed
procio's git operations (`toplevel`, `rev_parse`, `added_lines`, `tracked_files`, `untracked_files`, `blob_at`,
`git_cmd`, with `GitError` and `Oid`) are deleted by WO-procio-18. git goes through ccvcslib (above).

## Tests (rule 11)
- ZUT (coders): Cmd and argument building, on data given. The pure lookup helpers (`names_to_try`, `pathext`,
  `effective_path`) are program-path's and its ZUTs prove them (SPEC-layers). No process in a ZUT.
- ZIT (zone test-writer): the runner on `true`, `false`, a missing program (NotFound), stdin echo through `cat`, a
  timeout on `sleep` (asserts TimedOut with the configured duration it echoes back, and that the child is gone;
  never a measured duration).
