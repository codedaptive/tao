# 0023. A new approver is checked, and three edges of the approvals check are settled

- Date: 2026-12-03
- Decided by: the designer, on Coord-cli's questions from the cli-approvals build (#5771, squash znvtqvnt). Each pick
  is the coordinator's; the designer added the error text for the file outside the repository. Bob is away; this is
  for his review.
- Spec change:
  - `SPEC-rules.md` WO-rules-10:
    - a change also brings an exception whose approver is new. The base has exceptions that cover it, and none
      names its approver's email;
    - the why `approved names no email` joins the list of whys;
    - the rules tests cover both.
  - `SPEC-baseline.md`, What a change loosened: a new approver is checked but not listed by `--loosened`.
  - `SPEC-cli.md` WO-cli-1:
    - under `check --base`, a base with no rule file is read as an empty one, while `--loosened` refuses it;
    - under `--loosened`, a `check` or `config` file outside the repository is exit 2, naming the rule and the
      file, with a fix;
    - the `approvals:` line is the `cctao rules` listing's last, after the exceptions expired;
    - the cli tests cover the first three.

## Why
- **Naming an approver is giving an approval.** Bob's review item asks that `approved` be recorded and verified
  (ADR 0012). Suppose a change rewrites the approver of an exception the base holds, and nothing checks it. Then the
  rule file names someone who never approved it. Anyone could write any approver this way, and the check that ADR
  0012 built would be bypassed by one edit. ADR 0012 checks an exception where "an approval is given and where a gate
  judges it". A new approver is such a place, so it is checked as an added exception is. Only the email counts,
  because git compares emails. A corrected name is not a new approval.
- **Turning `[approvals]` on costs one commit per approver.** Existing exceptions have free-text approvers. A change
  that turns `[approvals]` on must write each as an email, and each email is a new approver. So each approver commits
  their own lines, or those exceptions' findings come back until they do. That is the check doing its job: until
  then, nobody has verified who approved them.
- **`--loosened` lists weakenings, and a new approver lets nothing through** that the base did not. Bob's words
  were "lists every weakening"; an approver is not one.
- **A missing base rule file means something different to each command.** `check --base` must still report on a
  change that adds the rule file, the first change of a repository taking cctao up. With an empty base, that change
  brings every exception, so every one is checked. `--loosened` compares rules. With none at the base it has nothing
  to compare against, and its refusal, as built, tells the caller the base is likely the wrong one.
- **A file outside the repository cannot be compared.** git holds no copy of it at the base. Calling it unchanged
  would be a clean answer cctao cannot give ("not available" is never "clean"). Calling it changed would report a
  loosening nobody can see. So cctao says it cannot answer, with a fix that is true. As built, the error read "git
  could not read the commits since base" with the fix "Run cctao rules inside a git repository", and neither was
  true.
- **The `approvals:` line goes last.** "After the exceptions in force" could mean right after that list or after the
  exceptions as a whole. As built, it follows the expired list, so it closes the listing. The why `approved names no
  email` was built because a brought exception can carry free text. That happens when the base's `[approvals]`
  governs and now's file has none. The spec had not listed that why.

## Not chosen
- **Leaving an approver change unchecked, as WO-rules-10 first read.** Its list of brought exceptions came from
  `--loosened`, and `--loosened` rightly leaves approvers out. Following that list would let one edit bypass the
  check.
- **Listing a new approver in `--loosened`.** That would report something that loosens nothing as a loosening (exit
  1).
- **Checking an exception whose `reason` alone changed.** The reason names no one, so changing it claims no approval.
- **Reading a missing base rule file as empty under `--loosened` too.** A change that adds the rule file would then
  list every exception as `exception_added`. That may be useful to a gate, but it changes `--loosened`, which the
  review did not ask for. It is held for Bob's next review.
- **Skipping a file outside the repository, or always listing it as changed.** The first is a false clean; the second
  is a false loosening on every run.
