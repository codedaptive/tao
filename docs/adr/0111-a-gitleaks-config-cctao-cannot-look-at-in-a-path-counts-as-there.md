# 0111. A .gitleaks.toml cctao cannot look at in a path counts as there

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' question (#15261, FIX-FORWARD uqswsxtz#3). Their
  pick is taken for not found, not a folder and a folder; for any other failed look, the rule follows ADR 0097
  instead of failing.
- Spec change: SPEC-engines, the gitleaks row of the "Narrowed by" table. In a narrowed path, a `.gitleaks.toml`
  whose look fails for any reason other than nothing being there counts as there, as a `.gitleaksignore` already
  does. The row also says that the folder's own `.gitleaks.toml` is read by the gitleaks guard first.

## What changes
- `config_held.rs:5` counts a `.gitleaks.toml` only when the look succeeds, so any failed look reads as absent. In a
  narrowed path, a config cctao could not look at (permission denied, an I/O error) let the path go to gitleaks as a
  source of its own, and gitleaks run there would read that config.
- Now such a path counts as holding its own settings, and the rule runs over the folder. Not found and not a folder
  stay absent (ADR 0101); a folder stays held.

## Why
- **The same case already has its answer** (ADR 0097). In the rule's folder, a file gitleaks would read is vetted or
  the rule fails; in a narrowed path, running over the folder keeps gitleaks from reading the file, and that is
  enough. The two gitleaks names are read by gitleaks in the same way, so they get the same treatment.
- **The rule's folder needs no new line.** When the rule has no config of its own, the gitleaks guard reads the
  folder's `.gitleaks.toml` before the narrowing is decided, and a read that fails there already fails the rule
  (ADR 0094).
- **The cost is speed only.** A narrowed run becomes a run over the folder, as when a path holds its own settings.

## Not chosen
- **Failing the rule on any other failed look in a path (Coord-engines' pick):** stricter than needed. Running over
  the folder already keeps gitleaks from reading the file, and it would treat the two gitleaks names unlike each
  other.
- **The code as it was:** a config cctao could not look at was read by gitleaks unvetted.
