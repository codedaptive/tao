# 0089. A path holds gitleaks settings when gitleaks would read them

- Date: 2026-12-23
- Decided by: the designer while Bob was away, on engines' question (#13891, tao3-engines-tests, Orc #13825) and
  Orc's question on links (#13895).
- Spec change: SPEC-engines, the narrowed-runs table, the gitleaks row. The folder has a `.gitleaks.toml`, and a
  path holds its own settings, when gitleaks, run there, would read them. gitleaks follows a link at either name.
  - A `.gitleaks.toml` counts when it is a file or a folder, or a link to either. A dangling link does not count.
  - A `.gitleaksignore` counts when it is a file or a link to one. A folder, a link to a folder or a dangling link
    does not count.

  A path that holds its own settings is not narrowed, and the rule runs over the folder, as before.

## What changes
- A `.gitleaks.toml` folder still counts, as `gitleaks/settings_held.rs:10` counts it today.
- A link at either name counts as what it leads to. A dangling link does not count, and neither does a
  `.gitleaksignore` folder or a link to one, so a path that holds only one of those is narrowed like any other. Where
  the code differs, the change is engines' fix-forward.
- The top folder's `.gitleaks.toml`, which a narrowed run is given as `--config`, is judged by the same test.

## Why
- **The row exists so that narrowing does not change the outcome.** A run narrowed to a path would read that path's
  own settings, and a run over the folder would not. So what counts is what gitleaks itself would read there. The
  ruff text in SPEC-engine-settings works the same way: a folder at a settings name is not named, because ruff
  skips it.
- **The same holds for the top folder's `.gitleaks.toml`.** A run over the folder takes whatever gitleaks reads
  there, a folder included, and then fails. A narrowed run given that `--config` fails the same way, so the
  narrowed answer matches.
- **The designer ran gitleaks 8.30.1** (`gitleaks dir <folder> --log-level debug`, in throwaway folders under its
  scratchpad). For `.gitleaks.toml`:
  - a folder, or a link to a folder: `using existing gitleaks config ... from (--source)/.gitleaks.toml`, then
    `unable to load gitleaks config`, exit 1;
  - a link to a file: `using existing gitleaks config`, and that file's settings are used;
  - a dangling link: `no gitleaks config found ..., using default gitleaks config`.

  For `.gitleaksignore`:
  - a link to a file: `found .gitleaksignore file`, and its entries are read;
  - a folder, a link to one, or a dangling link: no `found .gitleaksignore file` line, and the scan runs as if
    there were none.

## Not chosen
- **engines' pick, "only a regular file counts":** take a path with a `.gitleaks.toml` folder, in a folder that
  has no `.gitleaks.toml` of its own. Narrowed to that path, gitleaks would take the folder as its config and fail,
  while the run over the folder passes. The answer would depend on the narrowing.
- **No link counts:** a link to a file is read by gitleaks as that file, so a narrowed run would silently use
  settings the run over the folder does not.
