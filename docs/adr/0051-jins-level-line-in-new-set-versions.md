# 0051. Jin's level line is allowed in standard@3 and comments@2

- Date: 2026-12-17
- Decided by: Dan-Creator through creator #8391 and Orc-Tao #8393 (required): the comment rules must allow Jin's
  level line. That it goes into new set versions, not into the released ones, was the designer's call while Bob was
  away (#8440), from SPEC-baseline's freeze. Creator confirmed it (#8453): "Released sets stay frozen, as
  SPEC-baseline says ... Nothing changes in place."
- Spec change: SPEC-baseline, new section "standard@3 and comments@2: Jin's level line". standard@3 is standard@2,
  and comments@2 is comments@1, each with `tm-change-adds-comment-*` also allowing a comment that begins
  `codechi:test`. standard@2 and comments@1 do not change, and they get the frozen-digest tests they were due at
  release.

## Why
- Jin reads a test's level from the line `# codechi:test <level>` (Python) or `// codechi:test <level>` on a test
  file's first lines, and every new test file carries it. The comment rules found it as an added comment, so no new
  test file passed both the tool check and Jin. The line is read by a tool, which is what the directive exception
  already covers in spirit. The released sets' files simply did not list it.
- standard@2 shipped in v1.0.0 and comments@1 in v1.1.0. A released version is frozen (SPEC-baseline, What the
  baseline is): "a later change is the next version ... so a repository's results move only when its rule file
  moves". Orc's first plan was to build the line into the released sets, reading "at least" in the directive list as
  room to add. That would have changed released files and their digests, which comments@1's own section rules out.
  New versions cost each repository one word in its rule file.
- Neither released set had its frozen-digest test, though both were due one at release. Without it nothing would have
  stopped this change from landing in place, so the tests come with this order.
- Patching the released sets in place, so that no repository has to edit its rule file, would break the freeze.
  Creator ruled against it (#8453).
