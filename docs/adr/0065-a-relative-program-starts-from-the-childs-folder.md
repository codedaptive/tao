# 0065. A relative program starts from the child's folder

- Date: 2026-12-19
- Decided by: the designer, on procio's pick (procio #9702, during WO-procio-35), under milestone tao 1 (house-rule
  test clean-up).
- Spec change: SPEC-procio, "How `run` finds the program". A program with a path separator is checked and spawned as
  an absolute path:
  - a relative one (`./x`, `sub/x`) is joined onto the `Cmd`'s cwd;
  - a relative cwd, or no cwd, is first joined onto cctao's own current folder;
  - a path where nothing exists is `NotFound` without a spawn; a file there that is not executable, or a folder, is
    spawned and fails as `Spawn` (Coord-procio #9712);
  - on unix argv[0] stays the program as given.
  The `Processes` contract suite holds a row for this, so the fake follows it.

## Why
- Before this change, the check and the spawn used different folders. `which_with` checked a relative path against
  cctao's own folder. The spawn passed the path as given, so the OS resolved it against `Cmd.cwd`. A program could
  pass the check and then fail to start, or the reverse.
- Rust's `Command::current_dir` documents a relative program with a cwd as "platform specific and unstable". Unix
  resolves it after changing to the child's folder, while Windows resolves it from the parent's. Spawning a path
  procio has made absolute starts the same file on every platform, as a bare name already does.
- The child's folder matches what a shell does after `cd` and what a caller writing `./x` beside `cwd` means.
- `NotFound` means only that nothing is there. Engines turn `NotFound` into "not available" (SPEC-procio,
  `ProcError`). An engine that is installed but cannot start is a fault to fix, and it must not read as an engine
  that is absent.
- The path is joined, not canonicalized. Canonicalizing would follow links and give Windows `\\?\` paths in errors
  and argv.
- Refusing relative programs outright was rejected. No caller in tao builds one today, but `run` starts them now,
  and a refusal would take away an answer the interface already gives.
