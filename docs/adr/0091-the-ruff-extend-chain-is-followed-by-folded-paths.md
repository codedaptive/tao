# 0091. The ruff extend chain is followed by folded paths, as ruff follows it

- Date: 2026-12-23
- Decided by: the designer while Bob was away, on engines' question (#14155) for fix-forward xvllqtyq#5, the hang on
  `sub/ruff.toml` extending `../sub/ruff.toml`.
- Spec change: SPEC-engine-settings, The settings file passed, gains "The extend chain":
  - the settings file passed is made absolute, against the run's working folder as the system gives it when the
    file is passed relative;
  - each `extend` is joined to the folder of the file that names it;
  - every path is folded by its names alone (`.` dropped, `..` removes the name before it), with no link resolved;
  - the folded path is the file read and the path compared, and a file reached twice is a cycle.

## What changes
- engines' fix-forward folds `.` and `..` by name, which is this rule. The folded path must also be the path
  read, not only the cycle key. Reading `link/../x` through the system goes where the link leads, so it reads a
  different file than ruff does.
- engines' pick, to compare the real file through `Files::resolve_file`, is not taken (see Not chosen).

## Why
- **cctao reads the settings ruff reads.** The silencers, the selectors and the stripped copy all come from the
  chain, so the chain has to be the one ruff follows. ADR 0089 used the same principle for gitleaks: what counts is
  what the engine itself would read.
- **The designer ran ruff 0.17.8** (`ruff check --config <file> --show-settings`, in throwaway folders under its
  scratchpad, with `link` a link to `a/b`):
  - `link/ruff.toml` extending `../x/ruff.toml`, passed as an absolute path through the link: ruff took
    `x/ruff.toml` beside `link` (line-length 11), not `a/x/ruff.toml`, where the link leads (line-length 22).
  - `link/c.toml` extending `../b/c.toml`, passed as an absolute path through the link: ruff read `b/c.toml`
    beside `link` and reported no cycle, though the real `a/b/c.toml` names itself.
  - The same `c.toml`, passed as `--config c.toml` from inside `link`: `Circular configuration detected:
    .../a/b/c.toml extends .../a/b/c.toml`. A relative path is made absolute against the working folder the system
    gives, which is the real folder.
  - `a/b/d.toml` extending `../b/d.toml`: `Circular configuration detected`, the hang the fix-forward ends.

## Not chosen
- **The real file through `resolve_file`:** in the second case above it would report a cycle that ruff does not
  have. In the first case it would read the file the link leads to, not the one ruff reads.
- **The path as written, unfolded:** `sub/ruff.toml` extending `../sub/ruff.toml` never repeats a written path, so
  the chain never ends. That is the hang.

## Settled with it
- 2026-12-24, Orc #15072 item 4 (engines' A5, tao 4), the designer while Bob was away: cctao dropped a ruff key whose
  value had the wrong type. A probe on ruff 0.17.8 shows that ruff refuses the whole file for `select = "E"`,
  `extend-select = "F"` or `ignore = "E501"`, with `invalid type: string ..., expected a sequence` and exit 2. Such
  a file now counts as one that does not parse, so cctao reads the chain as ruff does. Rated severity 3, a
  mismatch in what cctao reads, on the merged run's shape: ruff gets the settings file itself, or a copy with only
  the silencer keys taken out. A wrong-typed selector therefore reaches ruff, which fails the run, and a wrong-typed
  silencer that is taken out turns nothing off. engines confirms that shape in the order that builds this.
