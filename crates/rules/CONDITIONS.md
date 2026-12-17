# Rules conditions

## Engine::name

- A constant can use the engine name: `src/types/engine_name_tests.rs::name_is_usable_in_const_context`
- Clippy is written `clippy`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Clippy`)
- SwiftLint is written `swiftlint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`SwiftLint`)
- Ruff is written `ruff`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Ruff`)
- AstGrep is written `ast-grep`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`AstGrep`)
- Tessera is written `ting`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Tessera`)
- GolangciLint is written `golangci-lint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`GolangciLint`)
- Pylint is written `pylint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Pylint`)
- ClangTidy is written `clang-tidy`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`ClangTidy`)
- ShellCheck is written `shellcheck`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`ShellCheck`)
- Git is written `git`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Git`)
- Vulture is written `vulture`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Vulture`)
- Periphery is written `periphery`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Periphery`)
- Gitleaks is written `gitleaks`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Gitleaks`)
- CargoAudit is written `cargo-audit`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`CargoAudit`)
- Eslint is written `eslint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Eslint`)
- Mypy is written `mypy`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Mypy`)
- Pmd is written `pmd`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Pmd`)
- Detekt is written `detekt`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Detekt`)
- Rubocop is written `rubocop`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Rubocop`)
- Phpstan is written `phpstan`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Phpstan`)
- Dart is written `dart`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Dart`)
- Markdownlint is written `markdownlint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Markdownlint`)
- Yamllint is written `yamllint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Yamllint`)
- Actionlint is written `actionlint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Actionlint`)
- Hadolint is written `hadolint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Hadolint`)
- Vale is written `vale`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Vale`)
- Stylelint is written `stylelint`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Stylelint`)
- Sqlfluff is written `sqlfluff`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`Sqlfluff`)
- CargoMetadata is written `cargo-metadata`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`CargoMetadata`)
- SwiftPackage is written `swift-package`: `src/types/engine_name_tests.rs::each_engine_has_its_rule_file_name` (`SwiftPackage`)

## Engine::from_name

- `clippy` selects Clippy: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`clippy`)
- `swiftlint` selects SwiftLint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`swiftlint`)
- `ruff` selects Ruff: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`ruff`)
- `ast-grep` selects AstGrep: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`ast-grep`)
- `ting` selects Tessera: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`ting`)
- `golangci-lint` selects GolangciLint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`golangci-lint`)
- `pylint` selects Pylint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`pylint`)
- `clang-tidy` selects ClangTidy: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`clang-tidy`)
- `shellcheck` selects ShellCheck: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`shellcheck`)
- `git` selects Git: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`git`)
- `vulture` selects Vulture: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`vulture`)
- `periphery` selects Periphery: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`periphery`)
- `gitleaks` selects Gitleaks: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`gitleaks`)
- `cargo-audit` selects CargoAudit: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`cargo-audit`)
- `eslint` selects Eslint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`eslint`)
- `mypy` selects Mypy: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`mypy`)
- `pmd` selects Pmd: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`pmd`)
- `detekt` selects Detekt: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`detekt`)
- `rubocop` selects Rubocop: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`rubocop`)
- `phpstan` selects Phpstan: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`phpstan`)
- `dart` selects Dart: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`dart`)
- `markdownlint` selects Markdownlint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`markdownlint`)
- `yamllint` selects Yamllint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`yamllint`)
- `actionlint` selects Actionlint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`actionlint`)
- `hadolint` selects Hadolint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`hadolint`)
- `vale` selects Vale: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`vale`)
- `stylelint` selects Stylelint: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`stylelint`)
- `sqlfluff` selects Sqlfluff: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`sqlfluff`)
- `cargo-metadata` selects CargoMetadata: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`cargo-metadata`)
- `swift-package` selects SwiftPackage: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`swift-package`)
- The old name tessera also selects Tessera: `src/types/engine_from_name_tests.rs::each_rule_file_name_is_read` (`tessera`)
- Reject the empty name: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`""`)
- Reject `Clippy`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Clippy`)
- Reject `ast_grep`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`ast_grep`)
- Reject `SwiftLint`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`SwiftLint`)
- Reject ` ruff`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (` ruff`)
- Reject `golangci_lint`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`golangci_lint`)
- Reject `golangci`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`golangci`)
- Reject `clang_tidy`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`clang_tidy`)
- Reject `ClangTidy`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`ClangTidy`)
- Reject `ShellCheck`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`ShellCheck`)
- Reject `shell-check`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`shell-check`)
- Reject `PyLint`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`PyLint`)
- Reject `Git`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Git`)
- Reject `GIT`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`GIT`)
- Reject `git `: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`git `)
- Reject `Vulture`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Vulture`)
- Reject `Periphery`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Periphery`)
- Reject `VULTURE`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`VULTURE`)
- Reject `Gitleaks`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Gitleaks`)
- Reject `cargo_audit`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`cargo_audit`)
- Reject `cargo audit`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`cargo audit`)
- Reject `ESLint`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`ESLint`)
- Reject `markdownlint-cli2`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`markdownlint-cli2`)
- Reject `sql-fluff`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`sql-fluff`)
- Reject `MyPy`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`MyPy`)
- Reject `php-stan`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`php-stan`)
- Reject `Dart`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Dart`)
- Reject `Ting`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`Ting`)
- Reject `TING`: `src/types/engine_from_name_tests.rs::unknown_names_are_none` (`TING`)

## Kind::from_name

- quality selects Quality: `src/types/kind_from_name_tests.rs::quality`
- security selects Security: `src/types/kind_from_name_tests.rs::security`
- Reject `rule`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`rule`)
- Reject the empty name: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`""`)
- Reject `Security`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`Security`)
- Reject `QUALITY`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`QUALITY`)
- Reject `sec`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`sec`)
- Reject `style`: `src/types/kind_from_name_tests.rs::unknown_names_are_none` (`style`)

## Severity::name

- Error is written error: `src/types/severity_name_tests.rs::each_severity_has_its_rule_file_name` (`Error`)
- Warning is written warning: `src/types/severity_name_tests.rs::each_severity_has_its_rule_file_name` (`Warning`)
- Watch is written watch: `src/types/severity_name_tests.rs::each_severity_has_its_rule_file_name` (`Watch`)

## Severity::from_name

- error selects Error: `src/types/severity_from_name_tests.rs::each_rule_file_name_is_its_severity` (`error`)
- warning selects Warning: `src/types/severity_from_name_tests.rs::each_rule_file_name_is_its_severity` (`warning`)
- watch selects Watch: `src/types/severity_from_name_tests.rs::each_rule_file_name_is_its_severity` (`watch`)
- Reject `info`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`info`)
- Reject the empty name: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`""`)
- Reject `Error`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`Error`)
- Reject `WARNING`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`WARNING`)
- Reject `warn`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`warn`)
- Reject `Watch`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`Watch`)
- Reject `watching`: `src/types/severity_from_name_tests.rs::unknown_names_are_none` (`watching`)

## RelPath::new

- Convert backslashes to slashes: `src/types/rel_path_new_tests.rs::backslashes_and_leading_dot_slash_are_normalised`
- Remove a leading dot and slash after conversion: `src/types/rel_path_new_tests.rs::backslashes_and_leading_dot_slash_are_normalised`
- Strip repeated leading dot and slash pairs: `src/types/rel_path_new_tests.rs::every_leading_dot_slash_is_removed`
- Keep a clean path: `src/types/rel_path_new_tests.rs::a_clean_path_is_unchanged`
- Keep internal dot segments: `src/types/rel_path_new_tests.rs::inner_dot_segments_and_dotfiles_are_kept`
- Keep a leading dot in a file name: `src/types/rel_path_new_tests.rs::inner_dot_segments_and_dotfiles_are_kept`
- Normalized paths compare equal: `src/types/rel_path_new_tests.rs::both_spellings_compare_equal`
- An empty path stays empty: no test
- A lone `./` becomes empty: no test

## RelPath::as_str

- Return the stored path text: `src/types/rel_path_as_str_tests.rs::returns_the_path_text`

## Finding::new

- A number becomes a present line: `src/types/finding_new_tests.rs::line_is_stored_as_given` (`number`)
- Keep an optional line number: `src/types/finding_new_tests.rs::line_is_stored_as_given` (`some`)
- Keep an absent line: `src/types/finding_new_tests.rs::line_is_stored_as_given` (`none`)
- Keep the rule, engine, kind, severity, path, message and fix: `src/types/finding_new_tests.rs::every_field_lands_where_it_should_with_owner_none`
- Start without an owner: `src/types/finding_new_tests.rs::every_field_lands_where_it_should_with_owner_none`
- Keep a supplied column: `src/types/finding_new_tests.rs::col_passes_through`
- Keep an absent column: `src/types/finding_new_tests.rs::col_passes_through`

## Finding::line

- Return the stored line: `src/types/finding_line_tests.rs::line_reads_back_as_stored` (`Some(7)`)
- Keep the first line: `src/types/finding_line_tests.rs::line_reads_back_as_stored` (`Some(1)`)
- Keep zero: `src/types/finding_line_tests.rs::line_reads_back_as_stored` (`Some(0)`)
- Return None for an absent line: `src/types/finding_line_tests.rs::line_reads_back_as_stored` (`None`)

## Date::new

- Accept February 29 in a leap year: `src/scope/date_new_tests.rs::february_29_exists_only_in_a_leap_year`
- Reject February 29 in a common year: `src/scope/date_new_tests.rs::february_29_exists_only_in_a_leap_year`
- Accept February 29 in 2000: `src/scope/date_new_tests.rs::a_century_is_a_leap_year_only_when_divisible_by_400`
- Reject February 29 in 1900: `src/scope/date_new_tests.rs::a_century_is_a_leap_year_only_when_divisible_by_400`
- Reject February 30: `src/scope/date_new_tests.rs::a_day_past_the_months_length_is_refused`
- Accept April 30: `src/scope/date_new_tests.rs::a_day_past_the_months_length_is_refused`
- Reject April 31: `src/scope/date_new_tests.rs::a_day_past_the_months_length_is_refused`
- Reject month zero: `src/scope/date_new_tests.rs::month_and_day_out_of_range_are_refused`
- Reject month 13: `src/scope/date_new_tests.rs::month_and_day_out_of_range_are_refused`
- Reject day zero: `src/scope/date_new_tests.rs::month_and_day_out_of_range_are_refused`
- Reject year zero: `src/scope/date_new_tests.rs::year_out_of_range_is_refused`
- Reject year 10000: `src/scope/date_new_tests.rs::year_out_of_range_is_refused`
- Accept 9999-12-31: `src/scope/date_new_tests.rs::the_last_day_of_year_9999_exists`
- Keep the supplied calendar fields: `src/scope/date_new_tests.rs::the_fields_come_out_as_given`
- Reject day 32 in a 31-day month: no test
- Accept 0001-01-01: `src/scope/date_unix_secs_tests.rs::unix_secs` (`first date`)

## Date::parse

- Read a real day in YYYY-MM-DD form: `src/scope/date_parse_tests.rs::a_well_formed_real_day_parses_to_that_day`
- Reject an impossible day: `src/scope/date_parse_tests.rs::an_impossible_day_is_refused`
- Reject a short month: `src/scope/date_parse_tests.rs::a_short_field_is_refused`
- Reject a short year: `src/scope/date_parse_tests.rs::a_short_field_is_refused`
- Reject slash separators: `src/scope/date_parse_tests.rs::another_separator_is_refused`
- Reject leading text: `src/scope/date_parse_tests.rs::anything_before_or_after_is_refused`
- Reject trailing spaces: `src/scope/date_parse_tests.rs::anything_before_or_after_is_refused`
- Reject a time suffix: `src/scope/date_parse_tests.rs::anything_before_or_after_is_refused`
- Reject empty text: `src/scope/date_parse_tests.rs::empty_text_is_refused`
- Reject non-ASCII digits: `src/scope/date_parse_tests.rs::non_ascii_digits_are_refused`
- Reject punctuation in a number: `src/scope/date_parse_tests.rs::an_ascii_non_digit_in_a_field_is_refused`
- Reject a signed year: `src/scope/date_parse_tests.rs::a_sign_in_place_of_a_digit_is_refused`
- Read a zero-padded year: `src/scope/date_display_tests.rs::a_date_is_written_yyyy_mm_dd_zero_padded_and_parses_back` (`0001-02-03`)
- Read a leap day: `src/scope/date_display_tests.rs::a_date_is_written_yyyy_mm_dd_zero_padded_and_parses_back` (`2024-02-29`)
- Reject a short day: no test
- Reject year 0000: no test

## Date::from_unix_secs

- Second 0 gives 1970-01-01: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`epoch`)
- 86399 still gives January 1: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`last second of day`)
- 86400 gives January 2: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`next midnight`)
- 951782400 gives 2000-02-29: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`leap century`)
- 1700000000 gives 2023-11-14: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`within day`)
- 253402300799 gives 9999-12-31: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`last second held`)
- 253402300800 stays at 9999-12-31: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`first clamped second`)
- u64::MAX stays at 9999-12-31: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`maximum input`)
- Converting back with unix_secs gives midnight of the same day: `src/scope/date_from_unix_secs_tests.rs::from_unix_secs` (`midnight for {s}`)

## Date::unix_secs

- 1970-01-01 gives 0: `src/scope/date_unix_secs_tests.rs::unix_secs` (`epoch`)
- 1969-12-31 gives None: `src/scope/date_unix_secs_tests.rs::unix_secs` (`before epoch`)
- 0001-01-01 gives None: `src/scope/date_unix_secs_tests.rs::unix_secs` (`first date`)
- 2000-02-29 gives 951782400: `src/scope/date_unix_secs_tests.rs::unix_secs` (`leap century`)
- 2100-03-01 gives 4107542400: `src/scope/date_unix_secs_tests.rs::unix_secs` (`common century`)
- 9999-12-31 gives 253402214400: `src/scope/date_unix_secs_tests.rs::unix_secs` (`last date`)
- Converting back with from_unix_secs restores the date: `src/scope/date_unix_secs_tests.rs::unix_secs` (`round trip {date}`)

## Date::year

- Return the supplied year on a leap day: `src/scope/date_year_tests.rs::year` (`leap day`)
- Return 1 for the year of the first date: `src/scope/date_year_tests.rs::year` (`first date`)

## Date::month

- Return the supplied month on a leap day: `src/scope/date_month_tests.rs::month` (`leap day`)
- Return 1 for the month of the first date: `src/scope/date_month_tests.rs::month` (`first date`)

## Date::day

- Return the supplied day on a leap day: `src/scope/date_day_tests.rs::day` (`leap day`)
- Return 1 for the day of the first date: `src/scope/date_day_tests.rs::day` (`first date`)

## Exception::new

- Keep the rule, reason and approval: `src/scope/exception_new_tests.rs::the_fields_come_out_as_given_with_no_what_and_no_expires`
- Normalize the path: `src/scope/exception_new_tests.rs::the_fields_come_out_as_given_with_no_what_and_no_expires`
- Start without a message filter: `src/scope/exception_new_tests.rs::the_fields_come_out_as_given_with_no_what_and_no_expires`
- Start without an expiry: `src/scope/exception_new_tests.rs::the_fields_come_out_as_given_with_no_what_and_no_expires`

## Scope::build

- Compile valid path, exclusion and kit globs: `src/scope/scope_build_tests.rs::good_globs_build`
- Accept no globs: `src/scope/scope_build_tests.rs::no_globs_at_all_build`
- Name the invalid path glob: `src/scope/scope_build_tests.rs::bad_glob_in_paths_is_an_error_naming_it`
- Name the invalid exclusion glob: `src/scope/scope_build_tests.rs::bad_glob_in_exclude_is_an_error_naming_it`
- Name the invalid kit glob: `src/scope/scope_build_tests.rs::bad_glob_in_kit_paths_is_an_error_naming_it`
- Report a failure to compile the combined glob set: no test
- Accept a supplied but empty kit list: no test

## Scope::matches

- A double star matches at the root: `src/scope/scope_matches_tests.rs::double_star_matches_root_and_nested_files`
- A double star matches nested files: `src/scope/scope_matches_tests.rs::double_star_matches_root_and_nested_files`
- Reject a nonmatching extension: `src/scope/scope_matches_tests.rs::double_star_matches_root_and_nested_files`
- A single star matches one component: `src/scope/scope_matches_tests.rs::single_star_does_not_cross_a_separator`
- A single star cannot cross a slash: `src/scope/scope_matches_tests.rs::single_star_does_not_cross_a_separator`
- Exclusions win over includes: `src/scope/scope_matches_tests.rs::exclude_beats_include`
- Allow either named kit: `src/scope/scope_matches_tests.rs::kits_limit_the_paths`
- Reject paths outside all named kits: `src/scope/scope_matches_tests.rs::kits_limit_the_paths`
- Without paths the kits alone limit the match: `src/scope/scope_matches_tests.rs::kits_alone_are_the_scope_when_paths_are_empty`
- Without paths or kits include every file: `src/scope/scope_matches_tests.rs::empty_paths_cover_every_file`
- Apply exclusions even without paths: `src/scope/scope_matches_tests.rs::exclude_applies_when_paths_are_empty`
- Ignore a leading `./`: `src/scope/scope_matches_tests.rs::leading_dot_slash_in_the_file_is_ignored`
- A supplied empty kit list matches nothing: no test

## Rule::new

- Keep the id, engine and check: `src/scope/rule_new_tests.rs::the_given_fields_come_out_as_given`
- Default to quality: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Default to error severity: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Start without configuration: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Start with empty path and kit filters: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Start with empty fix and parameters: `src/scope/rule_new_tests.rs::the_rest_take_the_rule_files_defaults`
- Start without baseline metadata: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Do not require a base: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Start without required parameters or a reason to set the rule aside: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Start without YAML or cases: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Start with empty case parameters: `src/scope/rule_new_tests.rs::the_baseline_fields_take_their_empty_values`
- Apply at the root: `src/scope/rule_new_tests.rs::the_rule_applies_to_any_path` (`a.rs`)
- Apply in a subfolder: `src/scope/rule_new_tests.rs::the_rule_applies_to_any_path` (`src/lib.rs`)
- Apply at any depth: `src/scope/rule_new_tests.rs::the_rule_applies_to_any_path` (`crates/core/tests/x/y.txt`)
- Apply in hidden folders: `src/scope/rule_new_tests.rs::the_rule_applies_to_any_path` (`.github/workflows/ci.yml`)
- Start at position zero: `src/scope/rule_new_tests.rs::the_position_is_zero`

## Rule::applies

- A double star includes root files: `src/scope/rule_applies_tests.rs::double_star_glob_covers_a_root_file`
- A double star includes nested files: `src/scope/rule_applies_tests.rs::double_star_glob_covers_a_root_file`
- A single star stays within one component: `src/scope/rule_applies_tests.rs::single_star_does_not_cross_a_separator`
- Exclusion wins over inclusion: `src/scope/rule_applies_tests.rs::exclude_wins_over_include`
- Restrict matches to the named kits: `src/scope/rule_applies_tests.rs::kits_limit_the_rule`
- Without paths include every file: `src/scope/rule_applies_tests.rs::empty_paths_cover_every_file`

## Rule::cases

- Return the exact embedded cases: `src/scope/rule_cases_tests.rs::a_rule_carrying_cases_gives_those_exact_cases`
- A newly built rule has no cases: `src/scope/rule_cases_tests.rs::a_rule_built_by_new_gives_none`

## Rule::embedded_yaml

- Return the exact embedded YAML: `src/scope/rule_embedded_yaml_tests.rs::a_rule_carrying_yaml_gives_that_exact_text`
- Return None when absent: `src/scope/rule_embedded_yaml_tests.rs::a_rule_carrying_none_gives_none`

## Rule::ruff_ignore

- Missing ignore gives an empty list: `src/scope/rule_ruff_ignore_tests.rs::ruff_ignore_returns_string_items_in_order` (`absent`)
- Keep selectors in order: `src/scope/rule_ruff_ignore_tests.rs::ruff_ignore_returns_string_items_in_order` (`strings`)
- Skip non-string entries: `src/scope/rule_ruff_ignore_tests.rs::ruff_ignore_returns_string_items_in_order` (`mixed`)
- A scalar gives an empty list: `src/scope/rule_ruff_ignore_tests.rs::ruff_ignore_returns_string_items_in_order` (`not an array`)

## Rule::ruff_per_file_ignores

- Missing settings give an empty map: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`absent`)
- A scalar gives an empty map: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`not a table`)
- Keep selectors in order for each glob: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`valid`)
- Skip non-string selectors: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`mixed`)
- Skip globs without a list: `src/scope/rule_ruff_per_file_ignores_tests.rs::ruff_per_file_ignores_returns_globs_with_string_items` (`mixed`)
- Keep a glob with an empty selector list: no test

## Kit::holds

- Accept a file under any listed path: `src/rule_file/kit_holds_tests.rs::a_file_under_one_of_its_paths_is_held`
- Reject a file outside every path: `src/rule_file/kit_holds_tests.rs::a_file_under_none_of_its_paths_is_not_held`
- A kit without paths holds nothing: `src/rule_file/kit_holds_tests.rs::a_kit_with_no_paths_holds_nothing`

## ApprovalsBy::name

- Author is written author: `src/rule_file/approvals_by_name_tests.rs::each_way_is_named_as_the_rule_file_writes_it` (`Author`)
- Signature is written signature: `src/rule_file/approvals_by_name_tests.rs::each_way_is_named_as_the_rule_file_writes_it` (`Signature`)

## approver_email

- Extract the bracketed address: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana Lima <ana@example.com>`)
- Accept a bare address: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`ana@example.com`)
- Reject a name alone: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana Lima`)
- Use the last opening bracket: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana <a> Lima <ana@example.com>`)
- Reject a missing closing bracket: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana <ana@example.com`)
- Reject empty brackets: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana <>`)
- Reject multiple at signs: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`a@b@c`)
- Reject whitespace in a bare address: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`ana @example.com`)
- Reject empty text: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`""`)
- Reject whitespace inside brackets: `src/rule_file/approver_email_tests.rs::the_approver_email_of_each_approved_text` (`Ana <ana lima@x.com>`)
- Reject an empty local part: no test
- Reject an empty domain: no test
- Ignore text after the closing bracket: no test

## missing_param_names

- No requirements give no missing names: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`no required params, given None`)
- Ignore extra names when all requirements are met: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`every required given`)
- Name a single missing parameter: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`one missing`)
- Keep declaration order: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`several missing in declared order`)
- No table leaves every name missing: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`given None names every required`)
- An empty table leaves every name missing: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`given an empty table names every required`)
- Omit supplied names: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`given a table holding a`)
- A rule default does not count as supplied: `src/rule_file/missing_param_names_tests.rs::names_the_required_params_not_given_in_required_order` (`a default in params with given None is still named`)

## baseline_sets

- List the five built-in names with versions in held order: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`built into cctao`)
- Mark all five ready: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`built into cctao`)
- Keep the ready flag of each set even when false: `src/rule_file/baseline_sets_tests.rs::baseline_sets_lists_each_set_in_held_order_with_its_ready_mark` (`fixture`)

## baseline_rules

- Load an unready set in order: `src/rule_file/integration/baseline_rules_tests.rs::a_set_not_ready_loads_its_rules_in_order`
- Keep case parameters separate for passing and failing examples: `src/rule_file/integration/baseline_rules_tests.rs::a_set_not_ready_loads_its_rules_in_order`
- Load house@1 in order: `src/rule_file/integration/baseline_rules_tests.rs::house_1_loads_every_rule_in_set_order`
- Keep YAML and cases: `src/rule_file/integration/baseline_rules_tests.rs::house_1_loads_every_rule_in_set_order`
- Keep rules with missing parameters in position: `src/rule_file/integration/baseline_rules_tests.rs::house_1_loads_every_rule_in_set_order`
- Load all 39 house@2 rules in order: `src/rule_file/integration/baseline_rules_tests.rs::house_2_loads_every_rule_in_set_order`
- Load all 63 standard@2 rules in order: `src/rule_file/integration/baseline_rules_tests.rs::standard_2_loads_every_rule_in_set_order`
- Report an unknown set with its position and available alternatives: `src/rule_file/integration/baseline_rules_tests.rs::an_unknown_set_is_its_problem`
- Report malformed set names: no test
- Report unknown versions: no test
- Load comments@1 on its own: no test
- Load standard@1 on its own: no test

## RuleFile::new

- Keep the supplied folder: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with project settings taking priority: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with no owner: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start without approvals: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with no kits: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with no rules in either list: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start with no exceptions: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`
- Start without baseline sets or retired ids: `src/rule_file/rule_file_new_tests.rs::the_folder_is_kept_and_the_rest_is_empty`

## RuleFile::read

- An unreadable path gives one problem at line and column zero naming the path and the fix: `src/rule_file/rule_file_read_tests.rs::an_unreadable_path_is_one_problem_with_no_position`
- Invalid UTF-8 gives a read problem: no test
- Use the current folder for a bare file name: no test
- Resolve a relative check from the rule file folder: `tests/read_rule_file.rs::folder_is_the_rule_files_folder_and_resolves_the_check_file`
- Apply paths, exclusions and kit limits from disk: `tests/read_rule_file.rs::read_rule_scopes_by_paths_exclude_and_kit`
- Without paths include source files: `tests/read_rule_file.rs::rule_without_paths_applies_to_every_file` (`crates/core/src/a.rs`)
- Without paths include root files: `tests/read_rule_file.rs::rule_without_paths_applies_to_every_file` (`README.md`)
- Without paths include nested files: `tests/read_rule_file.rs::rule_without_paths_applies_to_every_file` (`Sources/App/Main.swift`)
- Without paths include generated files: `tests/read_rule_file.rs::rule_without_paths_applies_to_every_file` (`x/generated/y.rs`)
- Read the exception fields and match its message: `tests/read_rule_file.rs::exception_on_matches_rule_path_and_what`
- Report all errors with line numbers: `tests/read_rule_file.rs::broken_file_reports_every_problem_with_its_line`
- Keep local rules and exceptions after baseline rules: `tests/read_rule_file.rs::baseline_sets_keep_own_rule_and_exception`
- Locate an unknown set and suggest valid sets: `tests/read_rule_file.rs::baseline_sets_unknown_set_reports_entry_location_and_fix`
- Locate an unknown override and suggest a fix: `tests/read_rule_file.rs::baseline_sets_unknown_override_reports_rule_location_and_fix`
- Locate a reserved local id and suggest a fix: `tests/read_rule_file.rs::baseline_sets_reserved_own_id_reports_id_location_and_fix`

## RuleFile::parse_at

- Use the parent folder of a nested file: `src/rule_file/rule_file_parse_at_tests.rs::parse_at` (`nested`)
- Use `.` for a bare file name: `src/rule_file/rule_file_parse_at_tests.rs::parse_at` (`bare`)
- Return the parse problem at its line: `src/rule_file/rule_file_parse_at_tests.rs::parse_at` (`syntax`)

## RuleFile::parse

- Keep the supplied folder for resolving rule checks: `src/rule_file/rule_file_tests.rs::folder_is_kept_and_resolves_a_rules_check_file`
- Locate an unknown top-level key: `src/rule_file/rule_file_parse_tests.rs::check_1_unknown_key_at_top_level_in_a_kit_in_a_rule_and_in_an_exception`
- Locate an unknown kit key: `src/rule_file/rule_file_parse_tests.rs::check_1_unknown_key_at_top_level_in_a_kit_in_a_rule_and_in_an_exception`
- Locate an unknown rule key: `src/rule_file/rule_file_parse_tests.rs::check_1_unknown_key_at_top_level_in_a_kit_in_a_rule_and_in_an_exception`
- Locate an unknown exception key: `src/rule_file/rule_file_parse_tests.rs::check_1_unknown_key_at_top_level_in_a_kit_in_a_rule_and_in_an_exception`
- Locate an unknown engine at its value: `src/rule_file/rule_file_parse_tests.rs::check_2_unknown_engine_at_the_value`
- Report a duplicate id at the second value: `src/rule_file/rule_file_parse_tests.rs::check_3_duplicate_id_at_the_second_value`
- Reject an empty id: `src/rule_file/rule_file_parse_tests.rs::check_4_malformed_id_at_the_value`
- Reject characters outside lowercase ASCII letters, digits and dashes: `src/rule_file/rule_file_parse_tests.rs::check_4_malformed_id_at_the_value`
- Report a missing fix at the rule header: `src/rule_file/rule_file_parse_tests.rs::check_5_missing_fix_at_the_rule_header`
- Report a missing check at the rule header: `src/rule_file/rule_file_parse_tests.rs::check_6_missing_check_at_the_rule_header`
- Locate an undefined kit at its name: `src/rule_file/rule_file_parse_tests.rs::check_8_kit_named_but_not_defined_at_that_string`
- Locate an unknown exception rule at its value: `src/rule_file/rule_file_parse_tests.rs::check_9_exception_for_an_unknown_rule_at_the_value`
- Report a missing reason at the exception header: `src/rule_file/rule_file_parse_tests.rs::check_10_exception_missing_reason_at_its_header`
- Report a missing approval at the exception header: `src/rule_file/rule_file_parse_tests.rs::check_11_exception_missing_approved_at_its_header`
- Report a missing version at line 1 column 1: `src/rule_file/rule_file_parse_tests.rs::check_12_version_absent_at_1_1`
- Reject integer versions other than 1: `src/rule_file/rule_file_parse_tests.rs::check_13_version_not_the_integer_1_at_the_value`
- Reject a quoted version: `src/rule_file/rule_file_parse_tests.rs::check_13_version_not_the_integer_1_at_the_value`
- Reject paths outside an array: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value`
- Reject kits outside a table: `src/rule_file/rule_file_parse_tests.rs::a_value_of_the_wrong_type_is_a_problem_at_the_value`
- Report a missing id at the rule header: `src/rule_file/rule_file_parse_tests.rs::a_rule_missing_id_or_engine_is_a_problem_at_its_header`
- Report a missing engine at the rule header: `src/rule_file/rule_file_parse_tests.rs::a_rule_missing_id_or_engine_is_a_problem_at_its_header`
- Report a missing rule at the exception header: `src/rule_file/rule_file_parse_tests.rs::an_exception_missing_rule_or_path_is_a_problem_at_its_header`
- Report a missing path at the exception header: `src/rule_file/rule_file_parse_tests.rs::an_exception_missing_rule_or_path_is_a_problem_at_its_header`
- Locate an unknown severity: `src/rule_file/rule_file_parse_tests.rs::an_unknown_severity_is_a_problem_at_the_value`
- Suggest quality or security for an unknown kind: `src/rule_file/rule_file_parse_tests.rs::an_unknown_kind_is_a_problem_at_the_value`
- Reject a non-string kind: `src/rule_file/rule_file_parse_tests.rs::a_kind_of_the_wrong_type_is_a_problem_at_the_value`
- Default kind to quality: `src/rule_file/rule_file_parse_tests.rs::a_rule_kind_is_read_and_defaults_to_quality`
- Read security explicitly: `src/rule_file/rule_file_parse_tests.rs::a_rule_kind_is_read_and_defaults_to_quality`
- Require an owner for security rules: `src/rule_file/rule_file_parse_tests.rs::a_security_rule_without_a_top_level_owner_is_a_problem_at_its_kind`
- Reject a blank security owner: `src/rule_file/rule_file_parse_tests.rs::a_security_rule_with_a_blank_top_level_owner_is_a_problem_at_its_kind`
- Accept a nonblank security owner: `src/rule_file/rule_file_parse_tests.rs::a_security_rule_with_a_top_level_owner_is_no_problem`
- Report both the owner type error and missing security owner: `src/rule_file/rule_file_parse_tests.rs::a_top_level_owner_that_is_not_a_string_with_a_security_rule_is_two_problems`
- Keep whitespace around nonblank owners: `src/rule_file/rule_file_parse_tests.rs::owners_are_read_as_written_and_a_blank_one_is_none`
- Treat an empty owner as absent: `src/rule_file/rule_file_parse_tests.rs::owners_are_read_as_written_and_a_blank_one_is_none`
- Report one syntax error at its position: `src/rule_file/rule_file_parse_tests.rs::a_toml_syntax_error_is_one_problem_at_its_position`
- Return all problems sorted by line and column: `src/rule_file/rule_file_parse_tests.rs::every_problem_in_a_file_comes_back_in_line_and_column_order`
- A version alone gives an empty file: `src/rule_file/rule_file_parse_tests.rs::a_file_with_only_the_version_is_valid_and_empty`
- Keep kit names and paths: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Read the rule id, engine, check and configuration: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Keep the fix and parameters: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Limit the rule to its paths and kits: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Exclude matching generated files: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Read the exception message filter, reason, approval and expiry: `src/rule_file/rule_file_parse_tests.rs::the_spec_example_parses_to_its_fields`
- Without baseline leave all baseline lists empty: `src/rule_file/rule_file_parse_tests.rs::baseline_absent_reads_as_before_with_the_new_fields_empty`
- Put baseline rules before local rules: `src/rule_file/rule_file_parse_tests.rs::baseline_sets_rules_come_first_then_the_files_own`
- Keep retired ids in set order: `src/rule_file/rule_file_parse_tests.rs::baseline_sets_rules_come_first_then_the_files_own`
- Set aside rules missing required parameters with a reason: `src/rule_file/rule_file_parse_tests.rs::baseline_sets_rules_come_first_then_the_files_own`
- Change only the named severity: `src/rule_file/rule_file_parse_tests.rs::baseline_override_severity_changes_only_its_rule`
- Replace paths and exclusions when overridden: `src/rule_file/rule_file_parse_tests.rs::baseline_override_paths_and_exclude_rescope_the_rule`
- Merge override parameters by key: `src/rule_file/rule_file_parse_tests.rs::baseline_override_params_merge_into_the_sets`
- Remove disabled rules: `src/rule_file/rule_file_parse_tests.rs::baseline_override_off_removes_the_rule_and_an_exception_may_still_name_it`
- Allow an exception to name a disabled rule: `src/rule_file/rule_file_parse_tests.rs::baseline_override_off_removes_the_rule_and_an_exception_may_still_name_it`
- Activate a rule when its override supplies required parameters: `src/rule_file/rule_file_parse_tests.rs::baseline_required_param_given_by_an_override_makes_the_rule_apply`
- Accept an exception for a baseline rule: `src/rule_file/rule_file_parse_tests.rs::baseline_exception_naming_a_baseline_rule_is_accepted`
- Name ready choices for an unknown set: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_unknown_set`
- Name ready versions for an unknown version: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_unknown_version`
- Reject a nonnumeric version: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_malformed_entry`
- Reject a second version of the same set: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_set_taken_twice`
- Reserve the tm- prefix for baseline rules: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_own_id_with_the_baseline_prefix`
- Reject an override outside the selected sets: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_of_an_id_not_in_the_taken_sets`
- Reject overrides without a baseline: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_with_no_baseline_key`
- Locate an unknown override key: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_with_an_unknown_key`
- Reject scalar override paths: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_with_a_wrong_type`
- Require a boolean off switch: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_override_off_not_a_boolean`
- Report set problems at the baseline entry: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_a_set_files_own_problem`
- Locate a shared id at the later set: `src/rule_file/rule_file_parse_tests.rs::baseline_problem_the_same_id_in_two_sets`
- Require an owner at the entry of an active security set: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_without_an_owner_is_a_problem_at_its_entry`
- Accept a baseline security rule with an owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_with_an_owner_is_no_problem`
- Disabled security rules need no owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_turned_off_needs_no_owner`
- Security rules set aside need no owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_rule_not_applicable_needs_no_owner`
- Report unknown override rule and bad severity in order: `src/rule_file/rule_file_parse_tests.rs::baseline_override_with_a_bad_severity_and_an_unknown_rule_is_both_problems_in_order`
- A set default cannot satisfy a required parameter: `src/rule_file/rule_file_parse_tests.rs::baseline_set_default_for_a_required_param_leaves_the_rule_not_applicable`
- A discarded duplicate security rule needs no owner: `src/rule_file/rule_file_parse_tests.rs::baseline_security_copy_dropped_as_a_duplicate_needs_no_owner`
- Read signature approvals: `src/rule_file/rule_file_parse_tests.rs::the_approvals_table_is_read_and_none_without_it` (`signature`)
- Without an approvals table keep None: `src/rule_file/rule_file_parse_tests.rs::the_approvals_table_is_read_and_none_without_it` (`version only`)
- With author approvals reject free text without an email: `src/rule_file/rule_file_parse_tests.rs::the_approvals_table_is_read_and_none_without_it`
- Report a missing expiry at the exception header: `tests/read_rule_file.rs::exception_without_expiry_is_one_problem_at_the_header`
- Accept a real expiry date: `tests/read_rule_file.rs::exception_with_valid_expiry_is_read`
- Locate an impossible expiry at its value: `tests/read_rule_file.rs::impossible_expiry_is_one_problem_at_the_value`
- Reject an integer expiry: `tests/read_rule_file.rs::integer_expiry_is_one_problem_at_the_value`
- Default settings priority to project: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`absent`)
- Accept project priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`project`)
- Accept Tao priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`tao`)
- Reject unknown settings priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`unknown`)
- Reject non-string priority: `src/rule_file/settings_win_value_tests.rs::settings_win_value_is_read_and_checked` (`integer`)
- Reject an integer Ruff ignore list: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`ignore integer`)
- Reject a table as an ignore list: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`ignore table`)
- Locate a non-string ignore item: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`ignore item`)
- Require a table for per-file ignores: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`per-file array`)
- Require a list per glob: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`per-file value`)
- Locate a non-string selector: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`per-file item`)
- Accept both Ruff ignore forms: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`valid`)
- Reject an ignore starting with a dash: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`dashed ignore`)
- Reject a glob starting with a dash: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`dashed glob`)
- Reject a selector starting with a dash: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`dashed per-file selector`)
- Leave Ruff glob compilation to Ruff: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`uncompiled glob`)
- Do not apply Ruff types to Clippy: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`clippy wrong type`)
- Do not apply Ruff dash checks to Clippy: `src/rule_file/check_ruff_params_tests.rs::ruff_params_are_checked_when_parsing_a_rule` (`clippy dash`)
- Accept a string list for a typed override: `src/rule_file/integration/check_override_params_tests.rs::override_params_are_checked_against_the_types_the_set_declares` (`["drawer"]`)
- Reject a scalar instead of a list: `src/rule_file/integration/check_override_params_tests.rs::override_params_are_checked_against_the_types_the_set_declares` (`"drawer"`)
- Locate the mistyped list element: `src/rule_file/integration/check_override_params_tests.rs::override_params_are_checked_against_the_types_the_set_declares` (`["drawer", 3]`)
- Accept a Ruff ignore override: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`valid`)
- Reject an integer override for Ruff ignore: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`ignore integer`)
- Reject a dashed Ruff ignore override: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`ignore dash`)
- Reject a scalar per-file override: `src/rule_file/integration/check_override_params_tests.rs::ruff_override_params_are_checked_using_the_set_rule_engine` (`per-file value`)
- Load ten comments@1 rules in order: `src/rule_file/integration/comments_1_rule_file_tests.rs::a_rule_file_taking_only_comments_1_reads_clean_with_the_ten_comment_rules_in_order`
- Use ast-grep and error severity for comments@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::a_rule_file_taking_only_comments_1_reads_clean_with_the_ten_comment_rules_in_order`
- Require a base for comments@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::a_rule_file_taking_only_comments_1_reads_clean_with_the_ten_comment_rules_in_order`
- Combine comments@1 with standard@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::comments_1_goes_with_standard_1_and_each_house_version` (`standard@1`)
- Combine comments@1 with house@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::comments_1_goes_with_standard_1_and_each_house_version` (`house@1`)
- Combine comments@1 with house@2: `src/rule_file/integration/comments_1_rule_file_tests.rs::comments_1_goes_with_standard_1_and_each_house_version` (`house@2`)
- Report each duplicated rule shared by standard@2 and comments@1: `src/rule_file/integration/comments_1_rule_file_tests.rs::standard_2_with_comments_1_is_a_problem_for_each_comment_rule`
- Keep complete baseline cases: `src/rule_file/rule_file_parse_cases_tests.rs::a_set_rule_gives_its_whole_cases`
- Give local rules no embedded cases: `src/rule_file/rule_file_parse_cases_tests.rs::the_files_own_rule_has_no_cases`
- Preserve cases through overrides: `src/rule_file/rule_file_parse_cases_tests.rs::an_override_keeps_the_cases`
- Locate a missing failing case at its set entry: `src/rule_file/rule_file_parse_cases_tests.rs::a_set_rule_with_no_failing_case_is_a_problem_at_its_baseline_entry`
- Locate a missing case file at its set entry: `src/rule_file/rule_file_parse_cases_tests.rs::a_case_file_the_set_does_not_carry_is_a_problem_at_its_baseline_entry`
- Report all set case errors: `src/rule_file/rule_file_parse_cases_tests.rs::every_case_problem_of_a_set_is_reported`
- Treat a dollar sign literally in rule paths: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`rule paths`)
- Name the owner and location of a bad glob in rule paths: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`rule paths`)
- Treat a dollar sign literally in rule exclude: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`rule exclude`)
- Name the owner and location of a bad glob in rule exclude: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`rule exclude`)
- Treat a dollar sign literally in override exclude: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`override exclude`)
- Name the owner and location of a bad glob in override exclude: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`override exclude`)
- Treat a dollar sign literally in kit paths: `src/rule_file/rule_file_parse_globs_tests.rs::literal_metacharacter_matches_only_literal_paths` (`kit paths`)
- Name the owner and location of a bad glob in kit paths: `src/rule_file/rule_file_parse_globs_tests.rs::invalid_glob_reports_its_location_and_owner` (`kit paths`)
- Keep positions for rules set aside: `src/rule_file/rule_file_parse_order_tests.rs::a_not_applicable_rule_falls_between_the_rules_in_force_around_it`
- Number local rules after all baseline positions: `src/rule_file/rule_file_parse_order_tests.rs::the_files_own_rules_come_after_the_baseline_rules`
- Follow the declared set order: `src/rule_file/rule_file_parse_order_tests.rs::two_sets_follow_the_files_baseline_order`
- Keep positions through overrides: `src/rule_file/rule_file_parse_order_tests.rs::an_override_does_not_move_a_rule`
- Close gaps after disabling a rule: `src/rule_file/rule_file_parse_order_tests.rs::a_rule_turned_off_is_left_out_and_the_next_ones_close_up`
- Keep the check and YAML of a baseline ast-grep rule: `src/rule_file/rule_file_parse_yaml_tests.rs::a_set_ast_grep_rule_gives_the_carried_yaml_and_keeps_its_check`
- Preserve check and YAML through an override: `src/rule_file/rule_file_parse_yaml_tests.rs::an_override_changes_neither_check_nor_the_yaml`
- Do not attach embedded YAML to a local check at the same path: `src/rule_file/rule_file_parse_yaml_tests.rs::the_files_own_ast_grep_rule_has_no_yaml_even_at_a_carried_path`
- Report missing YAML at the set entry: `src/rule_file/rule_file_parse_yaml_tests.rs::a_set_rule_naming_yaml_the_set_does_not_carry_is_a_problem_at_its_baseline_entry`
- Accept version 1 in another TOML radix: no test
- Reject non-table kit entries: no test
- Reject a non-string kit owner: no test
- Reject non-array rule sections: no test
- Reject non-table rule entries: no test
- Reject non-string rule ids: no test
- Reject non-string engines: no test
- Reject non-string checks: no test
- Reject non-string fixes: no test
- Reject non-string configurations: no test
- Reject non-string severities: no test
- Reject non-string path list items: no test
- Reject non-array exclusions: no test
- Reject non-array kit lists: no test
- Reject non-array outside kit lists: no test
- Reject undefined outside kits: no test
- Exclude files in outside kits even when included: no test
- Combine paths from multiple named kits: no test
- Reject a check starting with a dash: no test
- Reject a configuration starting with a dash: no test
- Reject an allow value starting with a dash: no test
- Accept internal dashes: no test
- Require a parameter table: no test
- Read enforces and leaves as strings: no test
- Reject non-string enforces: no test
- Reject non-string leaves: no test
- Require a boolean only_with_base: no test
- Reject baseline-only keys on local rules: no test
- Reject a non-array exception section: no test
- Reject non-table exception entries: no test
- Reject non-string exception fields: no test
- Reject an empty message filter: no test
- Reject a whitespace-only message filter: no test
- Reject malformed expiry text: no test
- Normalize exception paths: no test
- Require a table for approvals: no test
- Reject an unknown approvals key: no test
- Reject a missing approval method: no test
- Reject a non-string approval method: no test
- Reject unknown approval methods: no test
- Accept an email under approvals: no test
- Reject a non-array baseline: no test
- Reject non-string set entries: no test
- Reject a missing set name: no test
- Reject a missing version suffix: no test
- Reject a version above the u32 limit: no test
- Accept leading zeroes in the version: no test
- Reject an unready set: no test
- Reject a non-array override section: no test
- Reject non-table override entries: no test
- Reject a missing override rule: no test
- Reject a non-string override rule: no test
- Reject repeated overrides: no test
- Reject non-string override severities: no test
- Reject non-array override exclusions: no test
- Reject override parameters outside a table: no test
- Reject dashed allow values in overrides: no test
- Reject a retired id still defined in another set: no test

## RuleFile::owner_for

- Use the matching kit owner: `src/rule_file/rule_file_owner_for_tests.rs::a_file_in_an_owned_kit_has_the_kit_owner`
- Use the first matching kit in file order: `src/rule_file/rule_file_owner_for_tests.rs::a_file_in_two_kits_has_the_owner_of_the_first_in_file_order`
- Fall back to the file owner outside all kits: `src/rule_file/rule_file_owner_for_tests.rs::a_file_in_no_kit_has_the_top_level_owner`
- Fall back when the kit has no owner: `src/rule_file/rule_file_owner_for_tests.rs::a_file_in_a_kit_with_no_owner_has_the_top_level_owner`
- Do not search later kits if the first has no owner: `src/rule_file/rule_file_owner_for_tests.rs::the_first_holding_kit_without_an_owner_gives_the_top_level_owner_over_a_later_kits`
- Return None without any owner: `src/rule_file/rule_file_owner_for_tests.rs::no_owner_anywhere_is_none`
- Fall back for a blank kit owner: `src/rule_file/rule_file_owner_for_tests.rs::a_blank_kit_owner_gives_the_top_level_owner`
- Keep surrounding spaces in owner names: `src/rule_file/rule_file_owner_for_tests.rs::owners_are_kept_as_written`

## RuleFile::rules_in_order

- Interleave active and set-aside rules by position: `src/rule_file/rule_file_rules_in_order_tests.rs::rules_and_not_applicable_rules_interleave_by_position`
- Order by position rather than id or storage order: `src/rule_file/rule_file_rules_in_order_tests.rs::the_order_is_by_position_not_by_id_or_list_order`
- Preserve ties with active rules first: `src/rule_file/rule_file_rules_in_order_tests.rs::rules_sharing_a_position_keep_rules_first_then_not_applicable_rules`
- Return an empty list for an empty file: `src/rule_file/rule_file_rules_in_order_tests.rs::an_empty_file_has_no_rules_in_order`

## RuleFile::rules_of_kind

- Return quality rules in file order: `src/rule_file/rule_file_rules_of_kind_tests.rs::quality_rules_in_file_order`
- Return security rules in file order: `src/rule_file/rule_file_rules_of_kind_tests.rs::security_rules_in_file_order`
- Return an empty list if none match: `src/rule_file/rule_file_rules_of_kind_tests.rs::no_rule_of_the_kind_is_empty`
- Skip set-aside rules of the requested kind: no test

## RuleFile::exception_on

- Match before expiry: `src/rule_file/rule_file_exception_on_tests.rs::a_covering_exception_holds_through_its_expires_day` (`day before expires`)
- Match on expiry: `src/rule_file/rule_file_exception_on_tests.rs::a_covering_exception_holds_through_its_expires_day` (`expires day`)
- Reject an expired exception: `src/rule_file/rule_file_exception_on_tests.rs::a_covering_exception_holds_through_its_expires_day` (`day after expires`)
- Keep undated exceptions in force: `src/rule_file/rule_file_exception_on_tests.rs::a_covering_exception_holds_through_its_expires_day` (`no expires`)
- Skip expired matches: `src/rule_file/rule_file_exception_on_tests.rs::an_expired_exception_is_passed_over_for_a_later_one_that_holds` (`later one holds`)
- Return None when no path matches: `src/rule_file/rule_file_exception_on_tests.rs::an_expired_exception_is_passed_over_for_a_later_one_that_holds` (`none covers`)
- Take the first matching exception in force: `src/rule_file/rule_file_exception_on_tests.rs::the_first_of_two_covering_exceptions_that_hold_wins`
- Match a substring in the finding message: `tests/read_rule_file.rs::exception_on_matches_rule_path_and_what`
- Reject a different message: `tests/read_rule_file.rs::exception_on_matches_rule_path_and_what`
- Reject a different path: `tests/read_rule_file.rs::exception_on_matches_rule_path_and_what`
- Reject a different rule on the same path: no test
- Return None without exceptions: no test

## RuleFile::exceptions_expired

- List expired exceptions in file order: `src/rule_file/rule_file_exceptions_expired_tests.rs::the_exceptions_past_their_date_are_listed_in_file_order` (`mixed file`)
- Omit undated exceptions: `src/rule_file/rule_file_exceptions_expired_tests.rs::the_exceptions_past_their_date_are_listed_in_file_order` (`mixed file`)
- Omit exceptions expiring today: `src/rule_file/rule_file_exceptions_expired_tests.rs::the_exceptions_past_their_date_are_listed_in_file_order` (`mixed file`)
- An empty file has no expired exceptions: `src/rule_file/rule_file_exceptions_expired_tests.rs::the_exceptions_past_their_date_are_listed_in_file_order` (`empty file`)
- Omit exceptions expiring later: no test

## RuleFile::split_exceptions

- Pair each earlier expiry with its date: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Keep exceptions expiring today in force: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Keep later expiries in force: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Keep undated exceptions in force: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Preserve file order in both lists: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`mixed in file order`)
- Return two empty lists without exceptions: `src/rule_file/rule_file_split_exceptions_tests.rs::split_exceptions` (`empty`)

## RuleFile::without_exceptions

- Drop every equal exception: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`equal only`)
- Keep exceptions differing only in path: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`equal only`)
- Leave the original unchanged: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`equal only`)
- Preserve the folder and rules: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`equal only`)
- An empty drop list keeps all exceptions: `src/rule_file/rule_file_without_exceptions_tests.rs::without_exceptions` (`empty drop`)

## RuleFile::exceptions_in_force

- Count an exception before expiry: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`before`)
- Count it on expiry: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`on`)
- Stop counting after expiry: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`after, undated remains`)
- Count undated exceptions: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`after, undated remains`)
- Return zero without exceptions: `src/rule_file/rule_file_exceptions_in_force_tests.rs::exceptions_in_force` (`empty`)

## RuleFile::has_exception

- Find an equal exception: `src/rule_file/rule_file_has_exception_tests.rs::has_exception` (`equal`)
- Reject a difference in reason alone: `src/rule_file/rule_file_has_exception_tests.rs::has_exception` (`different reason`)
- Return false without exceptions: `src/rule_file/rule_file_has_exception_tests.rs::has_exception` (`empty`)

## RuleFile::add_project_rule

- Append a supplied rule last without renumbering: `src/rule_file/rule_file_add_project_rule_tests.rs::add_project_rule` (`append`)
- Leave rules unchanged for None: `src/rule_file/rule_file_add_project_rule_tests.rs::add_project_rule` (`none`)

## RuleFile::folder_in

- Join a relative folder to the base: `src/rule_file/rule_file_folder_in_tests.rs::folder_in` (`relative`)
- Resolve a dot folder at the base: `src/rule_file/rule_file_folder_in_tests.rs::folder_in` (`dot`)
- Keep an absolute folder unchanged: `src/rule_file/rule_file_folder_in_tests.rs::folder_in` (`absolute`)

## RuleFile::engines

- List repeated engines once: `src/rule_file/rule_file_engines_tests.rs::engines` (`first naming`)
- Keep first occurrence order: `src/rule_file/rule_file_engines_tests.rs::engines` (`first naming`)
- Return no engines for an empty file: `src/rule_file/rule_file_engines_tests.rs::engines` (`empty`)
- Skip engines only named by set-aside rules: `src/rule_file/rule_file_engines_tests.rs::engines` (`aside excluded`)

## RuleFile::has_engine

- Find a named engine: `src/rule_file/rule_file_has_engine_tests.rs::has_engine` (`present`)
- Reject an absent engine: `src/rule_file/rule_file_has_engine_tests.rs::has_engine` (`absent`)
- Ignore engines only named by set-aside rules: `src/rule_file/rule_file_has_engine_tests.rs::has_engine` (`aside only`)

## RuleFile::rules_of_engine

- Return only the requested engine in file order: `src/rule_file/rule_file_rules_of_engine_tests.rs::rules_of_engine` (`file order`)
- Return an empty list without matches: `src/rule_file/rule_file_rules_of_engine_tests.rs::rules_of_engine` (`none`)
- Skip set-aside rules for the requested engine: `src/rule_file/rule_file_rules_of_engine_tests.rs::rules_of_engine` (`file order`, `aside only`)

## RuleFile::rule

- Return the matching rule: `src/rule_file/rule_file_rule_tests.rs::rule` (`found`)
- Return None for a missing id: `src/rule_file/rule_file_rule_tests.rs::rule` (`missing`)
- Ignore a set-aside id: `src/rule_file/rule_file_rule_tests.rs::rule` (`aside only`)
- Return the first matching id: `src/rule_file/rule_file_rule_tests.rs::rule` (`duplicate`)

## RuleFile::is_watch

- Recognize watch severity: `src/rule_file/rule_file_is_watch_tests.rs::is_watch` (`watch`)
- Reject error severity: `src/rule_file/rule_file_is_watch_tests.rs::is_watch` (`error`)
- Reject warning severity: `src/rule_file/rule_file_is_watch_tests.rs::is_watch` (`warning`)
- Return false for an unknown id: `src/rule_file/rule_file_is_watch_tests.rs::is_watch` (`unknown`)

## RuleFile::rule_with_check

- Match both engine and check: `src/rule_file/rule_file_rule_with_check_tests.rs::rule_with_check` (`match`)
- Reject the same check on another engine: `src/rule_file/rule_file_rule_with_check_tests.rs::rule_with_check` (`other engine`)
- Return the first matching pair: `src/rule_file/rule_file_rule_with_check_tests.rs::rule_with_check` (`first match`)

## RuleFile::has_rule

- Find an active id: `src/rule_file/rule_file_has_rule_tests.rs::has_rule` (`applicable`)
- Find a set-aside id: `src/rule_file/rule_file_has_rule_tests.rs::has_rule` (`aside only`)
- Reject an id absent from both lists: `src/rule_file/rule_file_has_rule_tests.rs::has_rule` (`neither`)

## RuleFile::cut_to_kind

- Filter active rules in order: `src/rule_file/rule_file_cut_to_kind_tests.rs::cut_to_kind` (`both in order`)
- Filter set-aside rules in order: `src/rule_file/rule_file_cut_to_kind_tests.rs::cut_to_kind` (`both in order`)
- Keep folder and exceptions: `src/rule_file/rule_file_cut_to_kind_tests.rs::cut_to_kind` (`both in order`)
- Return two empty rule lists without matches: `src/rule_file/rule_file_cut_to_kind_tests.rs::cut_to_kind` (`none`)

## RuleFile::is_set_aside

- Recognize a reference into the set-aside list: `src/rule_file/rule_file_is_set_aside_tests.rs::is_set_aside` (`set aside`)
- Reject a reference into active rules: `src/rule_file/rule_file_is_set_aside_tests.rs::is_set_aside` (`applicable`)
- Reject an equal clone: `src/rule_file/rule_file_is_set_aside_tests.rs::is_set_aside` (`clone`)

## loosened

- Ignore a stricter severity: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore wider paths: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore removed exclusions: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore new rules: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore removed exceptions: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Ignore newer set versions: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`tightened`)
- Return nothing for identical files: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`unchanged`)
- Ignore an approval change alone: `src/loosened/loosened_tests.rs::tightened_or_unchanged_files_give_nothing` (`new approver`)
- Report lower severity with old and new values: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Report a removed rule by id: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Order changes by base rule position: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Report added exceptions after rules: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Report dropped sets after exceptions: `src/loosened/loosened_tests.rs::rules_then_exceptions_then_sets_with_rules_by_position`
- Report a new parameter with its value: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report quality changing to security after parameters: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report a downgraded set with both versions: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report changed kit paths after sets: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report signature changing to author after kits: `src/loosened/loosened_tests.rs::rule_kinds_then_exceptions_then_sets_then_kits_then_approvals`
- Report a switch to Tao settings: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`project to tao`)
- Report a switch to project settings: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`tao to project`)
- Ignore unchanged project priority: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`project unchanged`)
- Ignore unchanged Tao priority: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`tao unchanged`)
- Place settings changes last: `src/loosened/settings_win_loosening_tests.rs::settings_win_changes_are_listed_in_both_directions_after_approvals` (`after approvals`)
- Ignore rules already set aside at the base: no test
- Report an active rule becoming inapplicable with its reason: no test
- Rank watch below warning: no test
- Report each removed path when paths remain: no test
- Report the first restriction to paths: no test
- Clearing paths removes the restriction: no test
- Report each added exclusion: no test
- Report each removed kit when kits remain: no test
- Report the first restriction to kits: no test
- Clearing kits removes the restriction: no test
- Report each added outside kit: no test
- Order parameter changes by key: no test
- Report raised numeric thresholds: no test
- Ignore equal or lowered numeric thresholds: no test
- Report each new Clippy allow entry in list order: no test
- Ignore removed Clippy allow entries: no test
- Report unranked parameter changes with both values: no test
- Report parameter removal: no test
- Report a changed check: no test
- Report a changed engine: no test
- Report a changed configuration: no test
- Report adding a base requirement: no test
- Ignore removal of a base requirement: no test
- Ignore security changing to quality: no test
- Report a later expiry: no test
- Report a widened message filter: no test
- Ignore a narrowed message filter: no test
- Ignore a changed exception reason alone: no test
- Use the latest covering expiry: no test
- Ignore set entries without an at sign: no test
- Do not order nonnumeric versions: no test
- Ignore reordered kit paths: no test
- Ignore added or removed kits: no test
- Report removal of approvals: no test
- Ignore stronger approvals: no test
- Ignore newly added approvals: no test

## brought_exceptions

- Return multiple results in file order: no test
- Treat a different rule as uncovered: no test
- Treat a removed message filter as wider: no test
- Treat a new message filter as narrower: no test
- Ignore changes to reason alone: no test
- An undated covering exception has no expiry limit: no test
- An undated covered exception gives no extension: no test
- Compare against the latest covering expiry: no test
- Return the new exception by reference with its path: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`added`)
- Return an extended exception with both dates: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`later expiry`)
- Skip unchanged exceptions: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`unchanged`)
- Skip an approval change alone: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`approved alone changed`)
- Skip a shorter exception: `src/loosened/brought_exceptions_tests.rs::added_or_later_exceptions_are_brought` (`earlier expiry`)

## brought_with_approvers

- Return multiple results in file order: no test
- Treat a different rule as uncovered: no test
- Treat a removed message filter as wider: no test
- Treat a new message filter as narrower: no test
- Ignore changes to reason alone: no test
- An undated covering exception has no expiry limit: no test
- An undated covered exception gives no extension: no test
- Compare against the latest covering expiry: no test
- Return a new exception with its loosening: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`added`)
- Return an extension with both dates: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`later expiry`)
- Return a new email without a loosening: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`another email`)
- Count an email replacing free text as new: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`from free text`)
- Ignore display name changes: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`other name`)
- Ignore ASCII email case: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`other case`)
- Return an extension with a new approver only once: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`later and new`)
- Do not count free text as a new email: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`no email now`)
- Ignore an email held by any covering exception: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`one of two coverers`)
- Include the changed filter in the new exception description: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`other what`)
- Only covering exceptions count when comparing email: `src/loosened/brought_with_approvers_tests.rs::added_later_or_newly_approved_exceptions_are_brought` (`other what, now's approver new against a coverer approved by another`)

## governing_approvals

- Keep the base method when both files specify one: `src/loosened/governing_approvals_tests.rs::the_base_governs_when_it_has_approvals` (`base author, now signature`)
- Use current approvals when the base has none: `src/loosened/governing_approvals_tests.rs::the_base_governs_when_it_has_approvals` (`base none, now signature`)
- Return None when neither file specifies approvals: `src/loosened/governing_approvals_tests.rs::the_base_governs_when_it_has_approvals` (`both none`)
- Keep base approvals after removal: `src/loosened/governing_approvals_tests.rs::the_base_governs_when_it_has_approvals` (`base signature, now none`)
