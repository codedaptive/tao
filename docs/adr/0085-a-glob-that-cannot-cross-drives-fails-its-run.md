# 0085. A per_file_ignores glob that cannot cross drives fails its run

- Date: 2026-12-23
- Decided by: the designer while Bob was away, on Orc-Tao #13542. It came from Kong's review of engines' squash
  rnpwxvml, where it rides as a FIX-FORWARD at severity 2.
- Spec change: SPEC-engine-settings, 1. The merge, How, "Tao's globs in the run". When the rule file's folder and
  the run's settings file's folder are on different Windows drives, a `per_file_ignores` glob with a `/` cannot be
  rewritten. Each rule of that run is then Failed with the why, and the run is not made.
- Widened the same day (engines #13558): "different drives" means different Windows path prefixes. That covers
  different drive letters, different UNC servers or shares, and a drive letter against a UNC share. None of these
  has a relative path between them, and ruff/path_from already treats them alike.

## What a user sees
A rule file whose ruff rule carries a `/` glob in `per_file_ignores`, and whose rule `config` points at a file on
another drive, gets that rule Failed, naming the glob and both folders. Before, it got findings that the glob was
meant to silence:
- before engines-one-homes, a `..` glob pointed at the wrong drive;
- since then, a drive-letter glob does not match in ruff.

In neither case did the glob silence anything, and nothing said so.

## Why
- **It is a run that cannot be made as asked.** SPEC-engine-settings already fails a ruff rule, with the why, when
  the count of silenced findings cannot be made. A run without Tao's silencer would report findings that the rule
  file turned off, and say nothing about it. Failed is the answer the spec gives everywhere else when "the engine
  is there but the run could not be made as asked". Failed is not clean, and it is not a false finding.
- **The case is rare and fixable.** The settings file is found inside the repository, which sits on one drive. Only
  a rule's `config` that names a file on another drive can cause this. The why names the glob and both folders, so
  the fix is plain: move the `config` file to the rule file's drive, or write the glob without a `/`.

## Not chosen
- **An absolute glob:** ruff does not match the drive-letter form engines builds (Orc #13542), and no proof at the
  tested ruff line shows a form that does. Writing it would silence nothing and still look as if it did.
- **No entry, plus a warning:** the run would report findings the rule file turned off. A warning on stderr does
  not change the report, the counts or the exit code, so a gate would read it as true findings.
