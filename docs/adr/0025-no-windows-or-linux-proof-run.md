# 0025. No Windows or Linux proof run; the code is portable by design

- Date: 2026-12-03
- Decided by: Bob, through creator #5855 (2026-12-03), standing until he is back: "STOP all Windows and Linux proof
  work. No GitHub Actions runs (disable or delete .github/workflows/ci.yml ...), no waiting on gammaAI, no Windows
  test tasks ... 'it is possible to write code that works on Windows without a Windows box ... design good code,
  design good tests, be smart and the code will work.' ... Keep writing portable code by design (no Unix-only calls
  without a Windows form); nothing blocks on proving it." The spec wording is the designer's, and so is keeping
  `make check-cross` in Done and Release. Bob is away; it is for his review.
- Spec change:
  - `SPEC-platforms.md`: "Where each platform is proven" becomes "Portable by design, run on the Mac". The whole
    suite runs on this Mac; Windows and Linux are type-checked by `make check-cross`; no Windows or Linux run is made
    or waited for. The workflow, runner and extra-check lines are gone; this Mac is the one proof machine. Gates,
    the advisory database, Release, Tests and Done follow.
  - `SPEC-accept.md` WO-orc-accept-versions: a line is tested in `make accept` on the Mac alone.
  - `SPEC-cli.md` WO-cli-4: install and uninstall's Windows tests are written and compiled, not run there.
  - `SPEC-rename.md` Done: no release waits for a Windows or Linux run.

## Why
- **Bob stopped the proof runs.** The Actions run (ADR 0019) and gammaAI were the only places the suite ran on
  Windows and Linux. With neither, a Done or Release line that waits for one can never hold, and v0.7.0 could not be
  cut.
- **Portable by design is what is left to require.** Bob's words: no Unix-only call without its Windows form. The
  Gates section already asks that of code and tests; it now says each form's tests are written to run on its
  platform, though only the Mac runs them.
- **`make check-cross` stays.** It already existed: it was Linux's whole proof before tao 10, and the Makefile
  says it catches code behind `cfg(windows)`. It runs on this Mac against targets already installed there, reaches
  no network and proves no behaviour; it only shows that the Windows and Linux forms, and their tests, compile.
  Shipping a v0.7.0 whose Windows code does not compile would break the promise outright, not leave it unproven.
- **The README claims only what was run.** A badge for a workflow that is gone, or text saying the suite runs on
  Windows, would claim a run nobody made.

## Not chosen
- **Keeping the Actions run as an extra check:** Bob said no Actions runs.
- **No check for Windows or Linux at all:** a release could then ship code that does not build there, which no test
  on the Mac would catch.
- **Running the Windows validation tests somewhere before v0.7.0:** Bob said no Windows test tasks and nothing
  blocks on proving it.
