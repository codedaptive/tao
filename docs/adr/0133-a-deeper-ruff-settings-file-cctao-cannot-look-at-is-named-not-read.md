# 0133. A deeper ruff settings file cctao cannot look at is named as not read

- Date: 2026-12-25
- Decided by: Orc-Tao while Bob was away, on engines' question (#16611, #16616); the designer agreed and wrote the
  line (#16619). This ADR records it on Kong's note (#16634, Orc-Tao #16636). The line first cited ADR 0111, which
  decides only the gitleaks row.
- Spec change: SPEC-engine-settings, the "settings file passed" bullet and its `ruff settings not read` warning. A
  deeper `.ruff.toml`, `ruff.toml` or `pyproject.toml` whose look fails for a reason other than nothing being there,
  such as permission denied, is named in the warning. The warning still fails no rule.

## What changes
- `settings_not_read.rs:55` takes the look's answer as `is_file_at(..).unwrap_or(false)`, so a deeper settings name
  that cctao could not look at was left out of the warning, as if nothing were there.
- Now it is named, the same as a deeper settings file that is there. Not found and not a folder stay absent (ADR
  0101), and a folder or a dangling link at the name is still not named, since ruff skips it.

## Why
- **The same principle as ADR 0111.** cctao cannot tell whether ruff would read a file it cannot look at. When
  cctao cannot tell, it treats the file as there, never as absent. For gitleaks that runs the rule over the folder.
  Here it names the file.
- **The warning is the only effect.** The line never changes the exit code or any rule's outcome. Naming a file that
  is not a settings file costs one extra name in a warning. Leaving out one that is would hide a file ruff skips under
  `--config`.
- **No rule fails.** ADR 0129 fails a rule for a config the engine would read and cctao cannot. These deeper files
  are the ones ruff does not read under `--config`, so a failed look at one stops nothing.

## Not chosen
- **Leaving the code as it was:** a failed look read as absent, though cctao cannot tell that nothing is there. ADR
  0111 turned down the same reading for gitleaks.
- **Failing the rule:** ruff does not read these files in the run, so the run's findings do not depend on them.
