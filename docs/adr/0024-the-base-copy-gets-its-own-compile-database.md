# 0024. The base copy gets its own compile database, and nested repositories come from their pins

- Date: 2026-12-03
- Decided by: the designer, on Orc-Tao's questions from engines' base-run hand-back (#5772, #5773). Orc's two
  recommendations are taken. Bob is away; this is for his review.
- Spec change, `SPEC-engines.md` WO-engines-base-run:
  - nested repositories are the paths of ccvcslib's `nested_repository_pins`, not `nested_repositories`;
  - a `compile_commands.json` or `compile_flags.txt` that would be linked into the base copy is written into it
    instead, with the head's paths made the copy's;
  - a compile database that cannot be read or rewritten makes the given rules `Failed`;
  - two test cases.

## Why
- **The base must be compiled as the base.** ADR 0011 makes `--base` catch "a changed declaration breaking an
  unchanged caller" by running the rules on the base and comparing. clang-tidy compiles each source with the flags a
  compile database gives, and a database names the head's sources and include folders, usually by absolute path.
  Linked into the copy, it points the base run's compile at the head's headers. A header the change broke would then
  break the base run too, and the finding it causes at an unchanged line would read as old. That is the very case
  Bob named, missed for C, C++ and Objective-C. Bob's rule for the review is "bring the code up to the promises".
- **Rewritten, not regenerated.** A fresh database for the base would mean running the project's build system
  (CMake, Bear, Xcode), which is slow, can reach the network, and is not cctao's to run. The head's database already
  holds the right flags. Only its places are wrong, and a place under the head's top has one twin under the copy's.
- **`..` from a link leads back into the head.** The database's `directory` is usually a build folder the copy links.
  A relative include taken from there, such as `-I../include`, would resolve through the link to the head's
  `include`. So such a path is made absolute under the copy first.
- **This is not the limit ADR 0011 accepted.** ADR 0011 links the head's dependencies and names the cost: "a problem
  that only a dependency upgrade causes, at an unchanged line, is not new". A compile database is not a dependency.
  It points at the repository's own code, which is exactly what the base run must take from the base.
- **`nested_repository_pins` lists the submodule.** ccvcslib's `nested_repositories` asks git with
  `--recurse-submodules`. So a submodule that is checked out shows up as its files and is never linked as a
  submodule. `nested_repository_pins` reads the index without recursing, from the top, and gives each gitlink. The
  spec named the wrong function for what it already said.

## Not chosen
- **Leaving the database linked and stating the limit.** That would weaken the promise to fit the code. The miss is
  Bob's own example.
- **Running clang-tidy on the base with no database.** clang-tidy then checks without flags. ENGINES.md already
  refuses that at head as findings "not your project's".
- **Copying every ignored file that might name the head's paths.** Nothing else was found that names the
  repository's own code. A cargo `target` keeps builds apart by path (ADR 0011), and the other linked folders hold
  installed tools. If another engine shows the same fault, it gets the same treatment by name.
