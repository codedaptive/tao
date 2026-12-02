# 0012. Approvals cctao can check, and every weakening with who made it

- Date: 2026-12-02
- Decided by: the designer, on Bob's order through creator #5012 (2026-12-02, REQUIRED, from a blind outside review
  of Tao): "Approvals: an exception's 'approved' must be checkable, not just text: record the approver and verify it
  against the commit's author or signature where the repo enables it, and --loosened lists every weakening with who
  made it." Bob's rule for the review: "bring the code up to the promises; never weaken the promise to fit the code."
  Spec lines and ADRs with no question to Bob; Bob is away, and this is written for his review on his return.
- Spec change:
  - `SPEC-rules.md`: WO-rules-10, new. It adds `[approvals]` with `by = "author" | "signature"` and the approver's
    email in `approved`. It says which exceptions are checked, whose table governs, how the commit that made an
    exception is found, the whys, and what git must answer. The rule-file example names an approver.
  - `SPEC-baseline.md`, What a change loosened: the kinds `--loosened` did not compare (params, check, engine, config
    and the files they name, kind, `only_with_base`, kits, `[approvals]`); `who` on every loosening; `approval` on a
    checked exception.
  - `SPEC-report.md` WO-report-2: an exception whose approval is not verified silences nothing; `unverified`, its
    count and text line; `approvals` in JSON.
  - `SPEC-cli.md` WO-cli-1: cli reads git for the approvals under `--base` and for `who` and the file bytes under
    `--loosened`; `cctao rules` names the approvals mode; tests.

## Why
- **The approval is the approver's commit.** git already records who made each change, and where a repository signs,
  who vouched for it. The commit that made the exception is the one place an approval can be checked without a
  service. `author` is the plain mode: anyone can set a commit's author, so it proves only that the commit names the
  approver. `signature` proves the approver's key signed the commit, so it is the stronger mode.
- **An email, because git compares emails.** `Name <email>` is how git writes a person. A bare email is accepted.
  Free text stays legal without `[approvals]`, so no existing rule file breaks: mortar's two exceptions read
  "orchestrator, 2026-11-13, ...". The check is the repository's to switch on, as Bob said.
- **Checked when a change brings an exception, against its base.** That is where an approval is given and where a
  gate judges it. Checking every exception on every run would walk the whole history of the rule file each time. An
  exception the base holds came in through a change that was judged then.
- **An unverified exception silences nothing.** If an exception let findings through while its approval failed, the
  check would be a note, not a check. Its findings come back, as an expired exception's do. The report lists it with
  why, so the fix is plain: have the approver make the commit.
- **The base's `[approvals]` governs.** Otherwise a change could remove the check and add the exception it would have
  refused, in one commit. Removing or softening the table is listed as a loosening.
- **cli reads the git, rules reads none.** rules depends on no workspace crate and runs nothing (SPEC-rules). cli
  already reads the base's rule file through ccvcslib for `--loosened`. report applies exceptions and takes the
  verdicts.
- **Every weakening means the ones cctao cannot rank too.** A threshold raised, a clippy lint allowed and
  `only_with_base` added are weakenings by their nature. A change of params, check, engine, config, or the file a
  check or config names can weaken in ways cctao cannot judge, so each is listed for a person to judge. Leaving them
  out would let a rule be emptied in place: an ast-grep YAML edited to match nothing, say. `quality` to `security`
  stops a rule refusing (exit 4, never 1). A kit's paths change what every rule naming it covers.
- **Who made it is the last commit that shows it.** A loosening is attributed to the last commit, not a merge, whose
  rule file shows it against its parent's. Where none does (uncommitted, or built up across commits), it says so
  rather than guess.
- **Signatures wait on one ccvcslib question.** Tao asks git only through ccvcslib, and no ccvcslib tag reads a
  commit's signature verdict. Until one does, `by = "signature"` verifies nothing, says why, and lets nothing through
  unchecked. `author` needs `commits_between` and `commit_details`, which ccvcslib v0.3.0 has, so Tao's pin moves
  from v0.2.1.

## Not chosen
- **A list of who may approve.** Bob asked that the approval be recorded and verified, not who may give it. The
  caller decides that today (SPEC-baseline). An `approvers` list is held for Bob's next review.
- **Verifying every exception on every run.** It costs a walk of the rule file's whole history on each check, and
  re-judges exceptions earlier changes already brought in.
- **Requiring an email in every rule file.** It would break every existing rule file on upgrade for a check the
  repository has not asked for.
- **Running gpg or ssh-keygen from cctao.** git already knows the repository's signing setup (format, program,
  allowed signers). Asking git keeps one answer.
- **A new exit code for unverified approvals.** The findings come back and the existing codes judge them.
  `--loosened` keeps 0 and 1, and its JSON carries `approval`.

## Amended 2026-12-02: a param loosening names its param
- Decided by: the designer, on Orc #5121, from rules squash uroptoty. Bob is away; it is for his review.
- Spec change: in `SPEC-baseline.md` (What a change loosened), `before` and `after` of `threshold_raised` and
  `params_changed` hold `key = value`, as TOML writes the value inline, instead of the bare value. This is how rules
  built it.
- Why: a loosening entry has `kind`, `about` (the rule id), `before` and `after`, and no field that names the param.
  With bare values, a rule with two thresholds, or any `params_changed`, would not say which param moved. The promise
  is every weakening listed so that a reader can act on it.
- Not chosen: **a `key` field.** It is one more field in the JSON for what the string already says.
- Also: Tao's ccvcslib pin moved to v0.4.1 at develop acbec6c. That tag has `commits_between` and `commit_details`,
  and no signature question, so `by = "signature"` still waits on ccvcslib.
