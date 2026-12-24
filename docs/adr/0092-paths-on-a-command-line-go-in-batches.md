# 0092. Paths on a command line go in batches, and three more engines answers

- Date: 2026-12-24
- Decided by: the designer while Bob was away. engines asked four questions from its severity 3 backlog (#14466,
  #14467). Orc's recommendations (#14474) were sent back to the spec's owner (#14487), and Orc set the batching to
  cover every engine that takes paths as arguments (#14489).
- Spec change:
  - SPEC-engines gains "Paths on a command line go in batches". It covers every run that names files or folders as
    arguments, and each command line stays within Windows' limit of 32,767 characters.
  - SPEC-engine-settings, The extend chain: on Windows, `--config` gets the plain `X:\...` form.
  - SPEC-layers, The environment is data: engines takes its variables as one plain list of (name, value) pairs.

## What changes
- **Batches (vwpp#2):** ast-grep put every narrowed path on one command line. ripgrep already batched, but against
  64 KiB (`ripgrep_batches.rs:3`), which is over Windows' limit. ESLint, RuboCop, Dart, PMD, detekt and the engines
  handed cctao's file list put their paths on the command line too. One shared batcher, with one limit, serves
  them all.
- **`--config` on Windows (rprm#8):** the settings file comes from the resolved rule folder. On Windows that is the
  verbatim `\\?\X:\...` form, so it is passed in plain form, through program-path's `strip_verbatim_disk`.
- **The environment (rprm#1):** engines read HOME and CARGO_HOME for cargo-audit, every `HADOLINT_` variable for
  hadolint, and the names its other engines need, through a port. The program now reads them and hands engines a
  plain list.
- **The markdownlint alias (ozpl#24):** no spec text. Each engine's alias stays with that engine's Entry, and the
  entry layer reaches it through an Entry field (house rule 4: each kit owns its data). It is how the code is laid
  out, not what cctao does.

## Why
- **Batches:** a narrowed check exists to cut the work (WO-engines-narrow). One that cannot start on Windows gives
  no answer at all. Holding every OS to the Windows limit keeps one code path, and that path is proven on macOS too.
  Each batched engine judges a named file on its own, so the batches together give the one run's answer.
  ripgrep's existing rule carries over: the first batch that fails fails the run.
- **`--config`:** the same reason ADR 0076 gave for the targets. An engine given a verbatim path can read it
  differently from the plain path it would join an `extend` to.
- **The environment:** SPEC-layers already keeps the environment out of logic. A port that reads it is the same
  read, one step removed. A plain value can be tested with no fake.

## Not chosen
- **Batching ast-grep alone:** it would leave the same overflow in ripgrep, ESLint, RuboCop, Dart, PMD and detekt,
  and keep two batchers (house rule 1).
- **A limit only on Windows:** it puts a branch that macOS never runs on the path every narrowed check takes.
- **A port for the environment:** a fake would have to stand in for what is only data.

## Settled with it
- 2026-12-24, Coord-engines #15045, the designer while Bob was away: vulture passes every git-ignored Python path in
  one `--exclude=` argument, and the batching bullet did not say what happens to it. A whole-program engine is
  never batched, because splitting its run would split the program it judges. When its command line would pass
  32,767 characters, the rule is Failed before the engine runs, with a why naming the limit. vulture's own bound of
  98,304 bytes on that argument goes: it sits above the limit, so it can never be the one that stops the run.
