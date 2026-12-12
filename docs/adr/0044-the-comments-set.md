# 0044. comments@1: the comment rules as a set of their own

- Date: 2026-12-11
- Decided by: Bob, 2026-12-11, through creator #7916: comments are deprecated, and Tao must catch a change that adds
  one on every team. Some repositories take no baseline set (jin and wuji keep their own rules; moot has no rule
  file), and none of them should take the whole standard set only to catch comments. Creator asked for a set of the
  comment rules alone, taken with `baseline = ["comments@1"]`. It is a feature, so it ships in Tao 1.1.0 or the
  next 1.x.0 (global rule 17). The designer's calls: the set's name and contents, keeping standard@2's ids, and
  what happens when a file takes both sets.
- Spec change: SPEC-baseline. "What the baseline is" now says three sets, the third being `comments`. A new section,
  "comments@1: the comment rules alone", follows "standard@2: the comment rule".

## Why
- The rules already exist, in standard@2. A set holding only those ten rules adds no new behaviour, and a repository
  can take it without taking 53 lints it never chose.
- The rules keep standard@2's ids, text and cases, so a finding, an exception or an override reads the same whichever
  set gave the rule. This is the same rule in two sets, not an id reused for a different rule.
- A rule file that takes both standard@2 and comments@1 holds each comment rule twice. As built, an id in two taken
  sets is a Problem ("Take only one of the two sets."). That is the right answer here too: standard@2 already
  carries the comment rules, so the file takes one set or the other.
- comments@1 is versioned and frozen like the other sets, so a later change to the comment rules is comments@2.
