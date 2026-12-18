# 0061. The base copy links what sits beside the repository's top

- Date: 2026-12-18
- Decided by: Bob, house rule 3 (2026-12-18, METHOD-no-false-stops-2026-12-18.md), Tao's part: "base copies keep
  relative dependency paths" (creator #8805, required; Orc-Tao #8807, #8828). How the copy keeps them was the
  designer's call.
- Spec change: SPEC-engines, "The head's environment, linked", new item "What sits beside the top, linked". The base
  copy's parent folder links each entry of the head top's parent folder except the top itself, so a path dependency
  one level up (`../ccsrvlib`) resolves in the copy as at head.

## Why
- The copy is `<tmp>/cctao-base-<pid>-<n>/base`. A dependency named relative to the top, such as cargo's
  `path = "../ccsrvlib"`, resolved there to a folder that does not exist. The base build failed while the head's
  passed, so the check stopped on a fault of the copy, not of the code.
- The copy's parent belongs to cctao and holds only `base`, so links beside it reach no one else's files. Removal
  already treats every link as a link, never followed.
- Only one level up is linked. That covers the sibling layout the teams use. Going higher would mirror arbitrary
  parts of the disk into the temporary folder.
- Rewriting each manifest's paths in the copy was rejected: it differs per engine and build tool, and it would change
  the files being checked.
- Bob's review item R10 (the base copy shares Jin's cargo build cache) also rewrites this section. It is folded in
  when Orc-Jin names the interface (#8776).
