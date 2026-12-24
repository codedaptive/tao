# 0097. A .gitleaksignore cctao cannot look at counts as there

- Date: 2026-12-24
- Decided by: the designer while Bob was away. Kong found both cases in engines' squash xlttuntu (xlttuntu#2 and #3),
  and Orc referred them with picks (#14970). Both picks are taken.
- Spec change: SPEC-engines.
  - The gitleaks guard refuses a `.gitleaksignore` in the rule's folder that is there but cannot be read as a file.
    It already did so for a file whose read fails; it now does so for a pipe, socket or device too, and for a look
    that fails.
  - The gitleaks row of the "Narrowed by" table counts a narrowed path as holding a `.gitleaksignore` in the same
    cases.

## What changes
- **xlttuntu#3:** `ignore_text.rs:6` treated a pipe or other non-file `.gitleaksignore` as absent. The spec named only
  a file or a link to one, so the case had no line. It now fails the rule, the why saying `not a regular file`.
- **xlttuntu#2:** `settings_held.rs:10` uses `is_file_at`, which is false on any failed look. So a narrowed path whose
  `.gitleaksignore` cannot be looked at was given to gitleaks as a source of its own, and gitleaks would read that
  file. Such a path now counts as holding one, and the rule runs over the folder, where gitleaks does not read it
  (ADR 0095).

## Why
- **What cctao cannot vet, it refuses or avoids** (ADR 0093, 0094, 0095). In the rule's folder the file would be read,
  so the rule fails. In a narrowed path, running over the folder already keeps gitleaks from reading the file, so
  that is enough.
- **Only nothing and what gitleaks skips count as absent.** Those are: nothing there, a dangling link, a folder or a
  link to one. Anything else might be read by gitleaks.
- **The cost is nil for real repositories.** A pipe or device named `.gitleaksignore` has no honest use. The narrowed
  case costs only speed: the rule runs over the folder, as it already does when a path holds its own settings.

## Not chosen
- **Treating a failed look as "not there" (the code as it was):** it lets an unvetted ignore list through whenever
  the look fails.

## Settled with it
- **"Not a folder" means nothing is there** (Coord-engines #14994). A narrowed path that is a file, such as
  `inside.txt`, makes the look at `inside.txt/.gitleaksignore` answer not a folder, on both host and the fake.
  Nothing can be under a file. Counting that answer as a failed look would turn every narrowed file into a run over
  the whole folder, for no gain. So both the refusal and the narrowing row treat not found and not a folder alike.
