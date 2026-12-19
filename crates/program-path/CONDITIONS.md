# program-path: conditions

program-path reads no environment variable; callers pass PATH, `Cmd.env`, `Cmd.env_remove` and PATHEXT.

## effective_path

- An untouched PATH keeps the inherited value. (test: `effective_path_tests::the_path_the_child_would_see`)
- An absent PATH stays absent when unrelated variables change. (test: `effective_path_tests::the_path_the_child_would_see`)
- A PATH assignment replaces the inherited value. (test: `effective_path_tests::the_path_the_child_would_see`)
- The last of multiple PATH assignments wins. (test: `effective_path_tests::the_path_the_child_would_see`)
- Removal without replacement gives no PATH. (test: `effective_path_tests::the_path_the_child_would_see`)
- A replacement wins over removal. (test: `effective_path_tests::the_path_the_child_would_see`)
- PATH keys ignore case only on Windows. (test: `effective_path_tests::the_path_the_child_would_see`)

## names_to_try

- Without extension rules try the name unchanged — `names_to_try_tests::names_to_try_cases`.
- Without extension rules a colon is literal — `names_to_try_tests::names_to_try_cases`.
- With extension rules a colon gives no candidates — `names_to_try_tests::names_to_try_cases`.
- Append valid extensions in listed order — `names_to_try_tests::names_to_try_cases`.
- A listed suffix matches regardless of ASCII case and keeps its spelling — `names_to_try_tests::names_to_try_cases`.
- Skip empty items — `names_to_try_tests::names_to_try_cases`.
- Skip dotless items — `names_to_try_tests::names_to_try_cases`.
- Skip a lone dot — `names_to_try_tests::names_to_try_cases`.
- Empty PATHEXT uses .COM, .EXE, .BAT, .CMD in order — `names_to_try_tests::names_to_try_cases`.
- All-invalid PATHEXT uses the same defaults — `names_to_try_tests::names_to_try_cases`.
- Skip items that are not UTF-8, defaulting if none remain — `names_to_try_tests::a_non_utf8_pathext_item_is_skipped`.

## pathext

- Off Windows, PATHEXT is ignored. (test: `pathext_tests::platform_extensions`)
- A missing Windows PATHEXT uses .COM, .EXE, .BAT, .CMD in that order. (test: `pathext_tests::platform_extensions`)
- Windows uses the supplied extensions in order. (test: `pathext_tests::platform_extensions`)

## Choices

Chose: On Windows no PATHEXT value uses the default list .COM, .EXE, .BAT, .CMD. (test: `pathext_tests::platform_extensions`)
