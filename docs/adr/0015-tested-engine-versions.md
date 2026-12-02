# 0015. Each engine runs only at versions cctao was tested with

- Date: 2026-12-02
- Decided by: the designer, on Bob's order through creator #5012 (2026-12-02, REQUIRED, from a blind outside review
  of Tao): "Adapters: a pinned, tested version range per engine, with its acceptance examples run against each
  supported version; a version outside the range is 'not available', never a silent different answer." Bob's rule
  for the review: "bring the code up to the promises; never weaken the promise to fit the code." Spec lines and ADRs
  with no question to Bob; Bob is away, and this is written for his review on his return.
- Spec change:
  - `SPEC-engines-common.md` WO-engines-entry: Tested versions only. Each entry lists its tested release lines; a
    version in none of them, or one that cannot be read, is not available, with its why; `availability_in` agrees.
  - `SPEC-engines.md` WO-engines-1: `availability_in` runs the version probe.
  - `SPEC-accept.md`: WO-orc-accept-versions, new. It defines an engine's acceptance examples, says how a line is
    tested and added, how many versions the run carries (one per engine per machine for v0.7.0), and what the report
    shows.

## Why
- **An adapter reads output, and output changes between versions.** A new minor version can rename a code, move a
  field or change a message. The reader then finds nothing, or something else, and cctao reports clean. "Not
  available" is the only honest answer for a version nobody ran the examples on.
- **A line is major and minor.** Linters put new and changed rules in minor releases, and patch releases fix them.
  Counting every patch as untested would make cctao not available after every fix release. Counting a whole major
  would cover rule changes nobody tested. Major and minor is where engines make the changes that matter.
- **The examples are the ones cctao already has.** Each engine's Done 9 case shows a known violation found with its
  rule, place and fix. Each built-in rule's baseline cases show its failing case caught and its passing case clean.
  Running both at a version is what "tested" means here.
- **An unreadable version is not available.** cctao cannot tell an untested version from a tested one without
  reading it, so it says so.
- **`availability_in` runs the probe.** Otherwise `cctao rules` would call an engine available that `cctao check`
  then refuses, and two commands would give two answers.
- **One version per engine per machine for v0.7.0.** Carrying two lines means installing each engine twice on every
  proof machine and running the examples with PATH pointed at each. That is real work for each of about 30 engines.
  The release lists exactly the lines its machines prove. More lines come by order, each with its proof.
- **The line comes with its proof.** A cctao without a line reads that engine as not available and cannot run the
  examples. So the change that adds a line carries the proof run that passes it.

## Not chosen
- **Exact versions only.** Every patch release would make the engine not available until a new cctao shipped.
- **A setting that lets a user run an untested version.** It would be the silent different answer Bob ruled out.
  It is held for his next review if users ask for it.
- **Warning instead of not available.** A warning beside a clean result is still a clean result.
