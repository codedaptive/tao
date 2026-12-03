# 0022. A good signature is git's `G`, and the signer is read as the approver is

- Date: 2026-12-03
- Decided by: the designer, when ccvcslib v0.5.0 brought `commit_signature` (Tao's pin since develop 413e2b9; Orc-Tao
  #5717). The verdict follows the pick in the cli-approvals preflight. Bob is away; this is for his review.
- Spec change:
  - `SPEC-rules.md` WO-rules-10, under `signature`:
    - good is git's `G` alone; `U`, `X`, `Y`, `R` and every other verdict are `no good signature`;
    - the signer's email is read as the approver's is, and compared as emails are;
    - signatures come from ccvcslib's `commit_signature`;
    - the fallback for a ccvcslib that cannot read signatures (`this cctao cannot read signatures`) is gone.
  - `SPEC-cli.md` WO-cli-1:
    - signatures come from `commit_signature`;
    - the rule file at each commit comes from `file_bytes_at_revision`;
    - the signature test no longer waits on ccvcslib.

## Why
- **The wait that ADR 0012 named is over.** ADR 0012 let `by = "signature"` verify nothing until a ccvcslib tag
  could read a commit's signature. v0.5.0's `commit_signature` reads it (git's `%G?`, `%GS` and `%GK`), and Tao pins
  v0.5.0, so no case is left for the fallback.
- **`G` is the one verdict that ties the key to a person.** `signature` is the stronger mode because the approver's
  key signed the commit (ADR 0012). git says `U` when the signature is good but the repository's settings do not
  vouch for the key: for ssh, when no allowed-signers line names it. Anyone can make a key that names any email, so
  a `U` proves only that some key signed. `X`, `Y` and `R` say the signature or its key has expired or been revoked,
  so the repository no longer vouches for it. `B`, `E` and an unsigned commit prove nothing.
- **The signer is read as the approver is.** git names a gpg signer as `Name <email>`, and an ssh signer by its
  allowed-signers principal, usually a bare email. WO-rules-10 already reads the approver with one rule: the text
  inside the last `<` and `>`, else the bare email. It also already compares emails with ASCII case ignored. Using
  both for the signer gives one comparison for gpg and ssh.
- **The rule file at a commit is read as bytes.** `file_at_revision` replaces bytes that are not UTF-8, so a rule
  file at a commit could read the same as now when it is not. `file_bytes_at_revision` gives the bytes as stored.

## Not chosen
- **Every verdict git calls a good signature (`G`, `U`, `X`, `Y`, `R`):** accepting `U` would accept a key anyone can
  make. `signature` would then prove no more than `author`.
- **Accepting an expired signature or key (`X`, `Y`):** the check runs when a change brings the exception, so the
  signature or key had already expired when the approval was judged. The approver can sign again with a current key.
- **Matching the whole signer against `approved`:** under gpg the name would then have to match as well, and git
  checks no name. An ssh principal carries no name.
