# 0139. A GitRepo probes a revision once, and lives for one command

- Date: 2026-12-27
- Decided by: Orc-Tao and Coord-procio where the spec left it open (procio-base-probe-once, WO-procio-120;
  Coord-procio #17824; Orc-Tao #17828), on creator #17773's sample of the git runs per base-file read. The
  designer picked the lifetime, on Kong's severity 3 at `crates/cli/src/app/ports_of.rs:3`, and wrote the text.
- Spec change: SPEC-layers, `Repo::read_no_follow_at_revision`. A new paragraph says repo-git probes the revision
  once per working-copy top and full revision id for one `GitRepo`, that `init` forgets the tops it kept, and that
  the program makes one `GitRepo` per command.

## What changes
- **Before,** every `read_no_follow_at_revision` call first probed that the revision could be read
  (`file_bytes_at_revision` on `.`), so a `--base` check ran the probe once per base file it read.
- **Now** a `GitRepo` remembers each working-copy top and full revision id whose probe succeeded and does not probe
  them again. A short id, or a probe that failed, probes again on every call, so an error is never remembered.
  `init` through the same `GitRepo` forgets the working-copy tops it kept, since a folder's top can change there.
- **The program makes one `GitRepo` per command** and lends it to every port set that command builds. Until now cli
  kept one in a process-lifetime static.

## Why
- **The probe answers the same for every file at one revision.** Running it once per file only repeated git runs.
- **A memo must not outlive what it remembers** (ADR 0135). The memo keeps which top a folder belongs to, and that
  can change between commands. A `GitRepo` made per command holds the rule however the program is run, and the
  probe-once saving all falls inside one command anyway.
- **Sharing it within the command** lets the engines' base runs and report's comparison use one probe for the
  revision.

## Not chosen
- **A spec sentence allowing a process-lifetime `GitRepo` because cctao runs one command per process.** It is true
  of the binary, but the rule would then rest on how the binary is called, not on the memo's own lifetime, and
  anything that runs several commands in one process (tests among them) would keep tops from an earlier command.
- **Remembering a failed probe.** A failure can come from a passing condition, and remembering it would repeat the
  failure for every later file.
- **One Repo call that reads many paths at one revision in one git run.** It changes What ports promises and is on
  the next-review list for the performance milestone.
