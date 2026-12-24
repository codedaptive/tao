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

## program_at

- A relative program joins onto an absolute `cwd`. (test: `program_at_tests::program_starts_from_the_child_folder`)
- With a relative `cwd`, the program joins onto `current.join(cwd)`. (test: `program_at_tests::program_starts_from_the_child_folder`)
- With no `cwd`, the program joins onto `current`. (test: `program_at_tests::program_starts_from_the_child_folder`)
- An absolute program comes back unchanged. (test: `program_at_tests::program_starts_from_the_child_folder`)
- The joined path keeps `..` without resolving it. (test: `program_at_tests::program_starts_from_the_child_folder`)

## separator_program

- An absolute program comes back unchanged even if reading the current folder failed. (test: `separator_program_tests::only_relative_bases_need_the_current_folder`)
- An absolute `cwd` supplies the base for a relative program without needing the current folder. (test: `separator_program_tests::only_relative_bases_need_the_current_folder`)
- For a relative program with a relative or absent `cwd`, a current-folder error comes back unchanged. (test: `separator_program_tests::only_relative_bases_need_the_current_folder`)
- With a relative `cwd`, the path matches `program_at` and keeps `..`. (test: `separator_program_tests::only_relative_bases_need_the_current_folder`)

## found

- A successful read gives `Ok(true)`. (test: `found_tests::only_absence_errors_mean_not_found`)
- `NotFound` and `NotADirectory` give `Ok(false)`. (test: `found_tests::only_absence_errors_mean_not_found`)
- Other errors retain their kind, including `PermissionDenied` and `Other`. (test: `found_tests::only_absence_errors_mean_not_found`)

## strip_verbatim_disk

- A verbatim disk path (`\\?\X:\...`, X an ASCII letter, either case) gives its plain `X:\...` form. (test: `strip_verbatim_disk_tests::strips_verbatim_disk_paths`)
- Any other path is returned as given: a bare `\\?\X:`, a verbatim UNC path, `\\?\X:/x`, a non-letter drive, a plain, unix or relative path. (test: `strip_verbatim_disk_tests::strips_verbatim_disk_paths`)

## folded

- Skip `.` components. (test: `folded_tests::folds_dot_components_by_text`)
- `..` cancels the preceding name. (test: `folded_tests::folds_dot_components_by_text`)
- A trailing `..` cancels the last name (`a/b/..` gives `a`, `/a/b/..` gives `/a`, `C:\a\b\..` gives `C:\a` on Windows). (test: `folded_tests::folds_dot_components_by_text`)
- Leading `..` components in a relative path are kept. (test: `folded_tests::folds_dot_components_by_text`)
- At a root, `..` stays at the root. (test: `folded_tests::folds_dot_components_by_text`)
- On Windows, `..` after a bare drive prefix such as `C:` is kept. (test: `folded_tests::folds_dot_components_by_text`)
- Every name after the result's first component stays a name, never a drive prefix, unless the result starts with a bare drive-shaped name such as `a:`: `dir\a:b.swift` keeps `dir` on Windows. (test: `folded_tests::folds_dot_components_by_text`)

## folder_marked

- A trailing separator or `.` component (`a/`, `a/.`, `a/./`) gives `true`. (test: `folder_marked_tests::only_a_trailing_separator_or_dot_component_marks_a_folder`)
- `notes.txt.`, `a/..` and `a/./b` give `false`. (test: `folder_marked_tests::only_a_trailing_separator_or_dot_component_marks_a_folder`)
- In `a\.`, the backslash counts as a separator only on Windows. (test: `folder_marked_tests::only_a_trailing_separator_or_dot_component_marks_a_folder`)

## dot_marked

- A final `.` component after a separator gives `true`, ignoring trailing separators (`a/.`, `a/./`, `a//.`, `a/.//`). (test: `dot_marked_tests::only_a_final_dot_component_after_a_separator_marks_a_path`)
- `.`, `a`, `a/`, `notes.txt.`, `a/..`, `a/./b` and `a/.b` give `false`. (test: `dot_marked_tests::only_a_final_dot_component_after_a_separator_marks_a_path`)
- `a\.` gives `true` on Windows and `false` on unix. (test: `dot_marked_tests::only_a_final_dot_component_after_a_separator_marks_a_path`)

## joined_parts

- Each non-empty '/'-separated part of `slashed` joins onto `base` in order; empty parts from doubled separators are skipped (`"a//b"`). (test: `joined_parts_tests::joins_non_empty_parts_onto_the_base`)
- A leading '/' adds no root; the parts join onto `base`. (test: `joined_parts_tests::joins_non_empty_parts_onto_the_base`)
- A trailing '/' adds no empty part. (test: `joined_parts_tests::joins_non_empty_parts_onto_the_base`)
- A single part with no '/' joins onto `base` as one component. (test: `joined_parts_tests::joins_non_empty_parts_onto_the_base`)
- An empty `slashed`, or one made only of '/', gives `base` unchanged. (test: `joined_parts_tests::joins_non_empty_parts_onto_the_base`)
