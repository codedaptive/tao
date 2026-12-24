# 0093. ast-grep loads no native code from the repository

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on engines' question (#14500, #14511) for security finding ozpl#27.
  Orc rated it severity 2 (#14517): loading the library also needs a setting from outside the repository, such as
  a user flag, a global config or a trust ast-grep remembers.
- Spec change: SPEC-engines gains "ast-grep loads no native code from the repository".
  - The ast-grep row's command gains `--custom-languages ignore`.
  - Every ast-grep rule is refused, Failed before anything runs, when the sgconfig ast-grep would read declares
    `customLanguages`, or when cctao cannot read or parse that sgconfig.

## What changes
- cctao passed no `--config`, so ast-grep found an sgconfig by itself. That sgconfig's `customLanguages` can name a
  native parser library, and the repository being checked may be hostile. Loading that library runs its code with
  the user's permissions.
- engines refuses the rule by name (the sgconfig and the key), as gitleaks and mypy silencers are refused (ADR
  0007). It also passes the `ignore` setting explicitly.

## Why
- **The designer ran ast-grep 0.51.3** (`ast-grep scan --rule <file> --json=stream`, in throwaway folders under its
  scratchpad, with an sgconfig that fails loudly when read):
  - `--rule` does not stop the sgconfig search. An `sgconfig.yml` two folders above the working folder was read.
  - `sgconfig.yaml` is read too.
  - The search starts at the working folder, not at the rule file's folder. An sgconfig only in the working folder
    was read for a rule file elsewhere. cctao runs ast-grep in the rule file's folder, so that folder and the ones
    above it are searched, which is what engines' `ast_grep_reads` lists.
  - With `customLanguages` naming a missing library, the default and `--custom-languages ignore` both print `Warning:
    custom languages are ignored ...` and go on scanning. `--custom-languages allow` tries to load it: `Error: Cannot
    load custom language library`.
  - `--custom-languages trust` needs an interactive terminal (`Error: Trusting custom languages requires an
    interactive terminal`). So whether an explicit `ignore` beats a project already trusted could not be proven.
    ast-grep says it "remembers the configuration path, not its contents". A trusted project whose sgconfig later
    changes would load the new library.
- **Refusing is the only answer that holds whatever ast-grep does with a remembered trust.** With no ast-grep run
  where customLanguages is declared, no setting can load the library.
- **Not available is never clean.** Under `ignore`, ast-grep skips the custom languages without an error. A rule in
  one of them would come back clean having checked nothing.

## Not chosen
- **Only `--custom-languages ignore`:** it rests on the unproven trust precedence, and it leaves a custom-language
  rule silently clean.
- **Refusing only the rules whose language is a custom one:** it still runs ast-grep beside the library, so it
  rests on the same unproven precedence.
- **A cctao-made `--config`:** it would change which sgconfig `ruleDirs`, `utilDirs` and globs apply, so cctao's
  answer would differ from the project's own ast-grep.
