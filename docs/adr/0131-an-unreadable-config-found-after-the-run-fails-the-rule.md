# 0131. An unreadable config found after the run fails the rule

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's question #16336 (engines-tao4-unreadable-config part B, tao
  4).
  - (a) goes against Orc's pick: the line changes, and the reads pass is not moved.
  - (b) takes Orc's pick: it is already within ADR 0129's line.
- Spec change: SPEC-engines-common, "A config cctao cannot read fails the rule". The block says when the rule fails
  for each kind of read, and that configs outside the repository count.

## What changes
- **(a) Configs read for the reads list.** ADR 0129's line assumed cctao reads every covered config before the run.
  engines makes the reads list after the run (`run_rules_listed.rs:44-53`). The list is built from
  `checked_files(rule, &run, ...)`, so it depends on the run. About 27 readers (`git_reads.rs:27` among them) read
  only there.
  - An unreadable config found that way now fails the rule when the list is made, in place of the run's outcome. The
    run's findings are not reported.
  - A config cctao reads before the run still fails the rule before the engine runs.
- **(b) Configs outside the repository.** A user or system config the engine reads, such as `/etc/gitconfig`,
  `~/.gitconfig` or `~/.cargo/config`, counts when cctao reads it for the rule. ADR 0129's line had no repository
  limit; this says so.

## Why
- ADR 0107's purpose is that a silencer is never honoured unseen: the rule must never read clean. A failure after
  the run meets that as surely as one before it.
- Moving the reads pass ahead of the run would mean computing the checked files before the run, which changes what
  the list covers. That is a restructure of the run, done only to save an engine run in a rare error case.
- A silencer in a user's or the machine's config is an exception outside the rule file just as much as one in the
  repository.

## Not chosen
- **Moving the reads pass ahead of the run** (Orc's pick for a): see Why.
- **Limiting the line to the repository:** it would let a silencer in a home or system config be honoured unseen.
  This has nothing to do with Bob's question tao4-install-links, which is about writing through links under the
  home folder.
