# 0019. The Windows and Linux proofs come from GitHub Actions

- Date: 2026-12-02
- Decided by: Bob, through creator #5264 (2026-12-02): "gammaAI is down until Monday and nobody can reach it. Move
  forward without it; nothing waits for it. Windows and Linux proofs now come from: (1) GitHub Actions on your repo
  ... running the full test suite on windows-latest, ubuntu-latest and macos-latest on every push to develop and
  main ... This is the proof the README badge rests on." The spec wording is the designer's, on Orc-Tao's request
  (#5267), and so is the reading of the Linux VM on omega as an extra check. Bob is away; it is for his review.
- Spec change:
  - `SPEC-platforms.md`, Where each platform is proven: the table names the three runners; new bullets for the
    workflow, the proof machines, `make accept` and the extra checks. Release and Done name the Actions run.
  - `SPEC-accept.md` WO-orc-accept-versions: a line is tested in `make accept` on the Mac or on an Actions runner.
  - `SPEC-rename.md` Done: `make accept` makes no Windows run now.

## Why
- **Nothing waits for gammaAI** (Bob). Its Windows run and the Linux run under its WSL were the only proof for both
  platforms. With it down, neither could be proven and v0.7.0 could not be cut.
- **One run at the commit proves all three.** The workflow runs the whole suite on each runner for every push to
  develop and main. GitHub keeps the run, `gh run view` reads it, and it is public, so the README's badge and the
  release record point at the same run.
- **macOS is in the run too.** Bob named macos-latest. A runner starts clean, so a pass there shows the suite needs
  nothing this Mac happens to hold. `make accept` stays on this Mac: it writes the acceptance report and runs the
  engines' acceptance examples (SPEC-accept).
- **`make accept` makes no Windows or Linux run.** It made both on gammaAI and exited 3 when they could not be made.
  Kept that way, it would exit 3 until gammaAI is back, and Done's "`make accept` is green" could not hold. The runs
  stay as extra checks, each run alone.
- **gammaAI and the Linux VM on omega are extra checks, not gates.** Bob says gammaAI "comes back as an extra check".
  He lists the VM on omega as "Linux on our own hardware" and names the Actions run as the proof the badge rests on.
  The designer reads the VM the same way as gammaAI: a release waits for one record, the Actions run. A failure on
  any of them is still a failing test, sent to the lane that owns it.
- **The runners are proof machines.** The workflow installs the engines the tests run, as gammaAI's owner did by
  hand. An engine's tested lines (ADR 0015) are proven on the runners as on the Mac.

## Not chosen
- **Waiting for gammaAI:** Bob ruled it out.
- **`make accept` reading the Actions run with `gh`:** the Mac's check would wait on a push and a hosted run, and
  would reach the network. The release record names the run instead.
- **The Linux VM on omega as the Linux proof, or as a second gate:** Bob named the Actions run as the proof. A second
  gate would be a second record to keep in step with the first, on a machine the team runs by hand.
