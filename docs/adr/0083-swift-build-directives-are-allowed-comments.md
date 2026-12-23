# 0083. Swift's build directives are allowed comments

- Date: 2026-12-23
- Decided by: the designer while Bob was away, on Orc-Tao #13503. Creator #13490 had found that 1.2.0's sets still
  flag the line. Creator's old branch `creator/swift-tools-version` (23d74488) made the same addition for
  comments@1 and standard@2, and it never landed.
- Spec change: SPEC-baseline gains standard@5, standard@6, comments@4 and comments@5. In each,
  `tm-change-adds-comment-swift` also allows a comment beginning `swift-tools-version:` or `swift-format-ignore` as
  a tool directive.
  - standard@5 is standard@3 with that change, and comments@4 is comments@2 with it. Their comment rules are at
    error.
  - standard@6 is standard@4 with that change, and comments@5 is comments@3 with it. Their comment rules are at
    warning.

## What a user sees
A change that adds or touches `Package.swift`'s `// swift-tools-version:` line gets no comment finding once its rule
file takes one of the new versions. Neither does a `// swift-format-ignore` line. The released versions still report
both lines, as they always did.

## Why
- **It is a tool directive:** SwiftPM refuses a manifest without that first line, so the comment cannot be removed.
  The comment rule allows "a comment the build, a compiler or a linter reads" (SPEC-baseline, standard@2), and that
  list says "at least". swift-format's ignore comments are the same kind, and listing them now saves a second round
  of versions.
- **New versions, not edits:** standard@3 and comments@2 are released, and standard@4 and comments@3 are in 1.2.0's
  closed list. A released version is frozen (SPEC-baseline, What the baseline is).
- **Both lines:** in-house repositories stay on a set with the comment rules at error (ADR 0060). An in-house Swift
  package would get an error it cannot fix, which is worse than the warning that other people's code gets.

## Not chosen
- **Only the warning line:** that leaves the error in-house teams hit, which is the worse case.
- **Adding it to standard@4 and comments@3 before 1.2.0:** Orc has closed 1.2.0's list. Keeping the release list
  fixed is Orc's call.
- **An `[[exception]]` in each rule file:** that is the stopgap until these versions ship. It covers the whole
  file and has to be renewed when it expires.
- **Allowing the line only as `Package.swift`'s first line:** the rule matches each directive by the text it starts
  with, the same way it matches `swiftlint:`, and the line means nothing anywhere else.
