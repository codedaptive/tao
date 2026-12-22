# 0071. A failed listing fails every rule

- Date: 2026-12-21
- Decided by: Bob, 2026-12-21, through Director-Tao #11148, answering question tao-failed-listing-2: "if Git cannot
  list files every rule fails with Git's error, exit 5". This was option (a), the designer's recommendation.
- Spec change (SPEC-baseline, Which rules apply):
  - New bullet: when git cannot list the rule file's folder inside a repository (a broken worktree `.git`, git
    stopped under load, git failing to start), each rule that would need the listing is Failed with git's error,
    and the run exits 5. A refused rule stays refused; a rule whose `exclude` covers every path keeps its no-file
    outcome (ADR 0068).
  - Which outcome wins: refusal, then a no-file outcome that needs no listing, then a failed listing, then the
    listed no-file outcomes, then not available, then the run.

## What a user sees
Before, cctao dropped git's error and ran every rule without the no-file test (engines'
`listed_in_folder`), so a check could pass with nothing reported. Now each such rule is Failed, naming git's error,
and the run's exit is 5, so the check never passes on rules that skipped the test.

## Why
- "Not available" is never "clean" (product rules), and neither is a run with no listing: the no-file test is part
  of every rule's answer.
- Failing each rule keeps the report whole: the user sees which rules could not be judged and why, where an exit 2
  before any rule would hide them.
- ShellCheck already fails this way outside a git repository (SPEC-baseline, Which outcome wins).

## Not decided here
A folder in no git repository is not a failed listing. It keeps what SPEC-cli gives it today; Bob was asked
only about a listing that fails inside a repository.
