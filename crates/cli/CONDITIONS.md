# cli

Each function or method in `src/app/` and `src/output/` visible outside its own file, with one line per condition and the test that checks it (`<path from crates/cli>::<test function>`, then the table row in brackets when the test is a table). A condition no test can reach yet keeps its line, marked `(no test: refactor candidate, <the seam it needs>)`.

## append_telemetry
- Absent home leaves no log: `src/app/integration/append_telemetry_tests.rs::unavailable_destination_or_repository` (`unset`)
- Empty home leaves no log: `src/app/integration/append_telemetry_tests.rs::unavailable_destination_or_repository` (`empty`)
- Missing repository top suppresses logging: `src/app/integration/append_telemetry_tests.rs::unavailable_destination_or_repository` (`no top`)
- First-parent root names the file with HEAD, version, report and time: `tests/world/telemetry_real.rs::merged_history_records_first_parent_root_and_fields`
- Unborn HEAD writes nothing: `tests/world/telemetry_real.rs::unborn_head_writes_no_telemetry`
- Failed write leaves output and target unchanged: `tests/world/telemetry_real.rs::symlink_file_is_refused`
- Failure resolving ancestor suppresses line: `src/app/integration/append_telemetry_tests.rs::conditions_failed_ancestor` (`HEAD~1`)

## approval_check_at
- Missing base file and no policy return unchecked without HEAD: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base file missing, no [approvals]`)
- Label invalid base with revision: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base file not TOML`)
- Bad base encoding is a usage error: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base not UTF-8`)
- Reject dash prefix before git: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`a -x.toml name`)
- Blob error names git cause and revision: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`blob_at's git error`)
- Apply base policy and record mismatch: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base [approvals] by author, one exception brought by another author`)
- Changed approver triggers verification: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`only the approver changed, by another author`)
- Non-UTF-8 name refused with --base remedy: `src/app/integration/approval_check_of_tests.rs::invalid_rule_names`
- Verified exception omitted from failures: `tests/world/approvals_real.rs::author_approver_ignores_case`
- Signature policy reports unsigned commit: `tests/world/approvals_real.rs::unsigned_is_not_verified`
- Bare file name uses current folder: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors` (`bare filename`)
- HEAD lookup error reported: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors` (`lookup-error`)
- Missing HEAD under policy refused: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors` (`HEAD names no commit`)
- History failure reported: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors` (`history-error`)
- Signature read error reported: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors` (`signature-error`)

## approval_check_of
- Preserve policy and skip verification: `src/app/approval_check_of_tests.rs::approval_check_of_rows` (`no base: by from the rule file, nothing checked`)
- Pass path, oid and revision for verification: `src/app/approval_check_of_tests.rs::approval_check_of_rows` (`a base: the seam's answer`)
- No policy or base returns default: `src/app/integration/approval_check_of_tests.rs::real_approval_errors` (`no policy`)
- Absent revision defaults to empty: `src/app/integration/approval_check_of_tests.rs::real_approval_errors` (`''`)
- Named base propagates approval error: `src/app/integration/approval_check_of_tests.rs::real_approval_errors` (`'old'`)

## approval_verdict
- Matching author verifies: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`author is the approver`)
- Ignore ASCII case: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`author in another case`)
- Mismatch names both emails: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`author is someone else`)
- Author mode ignores signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`author ignores a signature`)
- No signature fails: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`no signature read`)
- Extract bracketed email: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, signer Name <email>`)
- Accept bare email ignoring case: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, signer a bare email`)
- Name mismatched signer: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, another signer`)
- Compare unparsed signer literally: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, signer with no email`)
- Reject missing signer: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, no signer`)
- Reject untrusted signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`unknown validity`)
- Reject expired signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`expired signature`)
- Reject expired key: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`expired key`)
- Reject revoked key: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`revoked key`)
- Reject bad signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`bad`)
- Reject unverifiable signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`cannot check`)
- Reject unsigned commit: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`unsigned`)

## availability_at
- Resolved folder returns the engine's availability: `src/app/integration/availability_at_tests.rs::availability_at_answers_without_a_path_lookup` (`Tessera on an existing folder`)
- Missing folder returns NotAvailable with the resolution error: `src/app/integration/availability_at_tests.rs::availability_at_answers_without_a_path_lookup` (`a missing folder gives NotAvailable naming the folder and the io error`)

## base_compared
- Collect findings in order without changing head: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`findings on the base, in run order`)
- No runs leave head alone: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`no base runs`)
- Clean is not failed: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`a base run with no findings`)
- Replace matching head outcome with base failure and stderr: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`a failed base run`)
- Unavailable becomes failure with reason: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`a base run not available`)
- Ignore unmatched base id: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`a base run of an id the head lacks`)

## base_ids
- Select nonempty findings: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a run with a finding`)
- Skip clean: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a run with no finding`)
- Skip failed: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a failed run`)
- Skip unavailable: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a run not available`)
- Exclude git: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a git run`)
- Exclude count rules: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`an ast-grep count-mode run`)
- Keep run order: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`run order, not rule-file order`)
- Empty input selects nothing: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`no runs`)

## base_rule_file_from_bytes
- Parse valid rules in given folder: `src/app/base_rule_file_from_bytes_tests.rs::base_rule_file_from_bytes_reads_refuses_or_labels_the_problems` (`UTF-8 that parses`)
- Name file, revision and option to omit: `src/app/base_rule_file_from_bytes_tests.rs::base_rule_file_from_bytes_reads_refuses_or_labels_the_problems` (`not UTF-8`)
- Label syntax problems with revision: `src/app/base_rule_file_from_bytes_tests.rs::base_rule_file_from_bytes_reads_refuses_or_labels_the_problems` (`not TOML`)
- Label semantic problems with revision: `src/app/base_rule_file_from_bytes_tests.rs::base_rule_file_from_bytes_reads_refuses_or_labels_the_problems` (`TOML that fails the rule-file check`)

## base_usage_error
- Preserve what and fix under Usage: `src/app/base_usage_error_tests.rs::base_usage_error_carries_what_and_fix_as_written`

## baseline_exit
- No results exit 0: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`no rules`)
- All holds exit 0: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`all hold`)
- Broken exits 1: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`one broken`)
- Unavailable exits 3: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`one not available`)
- Broken beats unavailable: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`broken outranks not available`)
- Inapplicable exits 3: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`one not applicable`)
- Broken beats inapplicable: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`broken outranks not applicable`)

## baseline_json
- Empty array and all zero counts: `src/output/baseline_json_tests.rs::baseline_json_object` (`no rules`)
- Rule identity and engine follow input order: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Holds has null why: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Broken retains its reason: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Unavailable uses not_available and retains reason: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Inapplicable uses not_applicable and retains reason: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Count rules and each overall verdict, not cases: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)

## baseline_next
- Exit 0 needs no action: `src/output/baseline_next_tests.rs::baseline_next_text` (`nothing to do`)
- Exit 1 directs repair: `src/output/baseline_next_tests.rs::baseline_next_text` (`broken`)
- Exit 3 installs distinct missing engines in first order, skipping holds: `src/output/baseline_next_tests.rs::baseline_next_text` (`each engine once, in first-named order, skipping rules that hold`)
- Inapplicable alone points to reasons: `src/output/baseline_next_tests.rs::baseline_next_text` (`not applicable only`)
- Install before pointing to skipped rules: `src/output/baseline_next_tests.rs::baseline_next_text` (`not applicable and not available: both parts, install first`)
- Unknown check repeats its reason only once across cases: `src/output/baseline_next_tests.rs::baseline_next_text` (`unknown check only: the why itself, no install`)
- Install before reasons before skipped pointer: `src/output/baseline_next_tests.rs::baseline_next_text` (`absent, unknown check and not applicable: install, then the why, then the pointer`)
- Missing clippy-driver installs clippy: `src/output/baseline_next_tests.rs::baseline_next_text` (`EngineNotOnPath, clippy's own clippy-driver missing: install clippy`)
- Engine cause drives install regardless of wording: `src/output/baseline_next_tests.rs::baseline_next_text` (`EngineNotOnPath with a why that is not the PATH sentence: install ruff`)
- Passing case alone can request install: `src/output/baseline_next_tests.rs::baseline_next_text` (`failing case holds, passing case EngineNotOnPath: the passing case alone asks for the install`)
- Missing cargo gives reason, not install: `src/output/baseline_next_tests.rs::baseline_next_text` (`HelperNotOnPath, clippy's helper cargo missing: the why itself, no install`)
- Helper cause overrides apparent engine absence: `src/output/baseline_next_tests.rs::baseline_next_text` (`HelperNotOnPath whose why names the engine's program: the why itself, no install`)
- Unclassified reason passes through: `src/output/baseline_next_tests.rs::baseline_next_text` (`no cause: the why itself, no install`)
- Other cause gives reason only: `src/output/baseline_next_tests.rs::baseline_next_text` (`Other, no Cargo project: the why itself, no install`)
- Other exit points to output: `src/output/baseline_next_tests.rs::baseline_next_text` (`unrecognized exit`)
- Exit 3 without results gives empty text: `src/output/baseline_next_tests.rs::baseline_next_text` (`no skipped results`)
- Ignore unavailable cases of inapplicable rules: `src/output/baseline_next_tests.rs::baseline_next_text` (`only unavailable verdicts contribute causes, in case order`)
- Keep distinct reasons failing first: `src/output/baseline_next_tests.rs::baseline_next_text` (`only unavailable verdicts contribute causes, in case order`)

## baseline_text
- No results give only zero counts: `src/output/baseline_text_tests.rs::baseline_text_lines` (`no rules`)
- Print set, rule, engine and verdict in order: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- Suppress holding cases: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- Broken cases include reasons failing first: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- Unavailable cases include reasons even under broken rules: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- Inapplicable cases include reasons: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- End with counts by rule verdict and newline: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)

## BaselineRuleResult::verdict
- Both holds give holds: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`both hold`)
- Failing broken suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`failing broken`)
- Passing broken suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`passing broken`)
- Failing unavailable suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`failing not available`)
- Passing unavailable suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`passing not available`)
- Passing broken beats unavailable: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`broken beside not available`)
- Failing broken beats unavailable: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`not available beside broken`)
- Failing inapplicable suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`failing not applicable`)
- Passing inapplicable beats unavailable: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`not applicable beside not available`)
- Broken beats inapplicable: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`broken beside not applicable`)

## BaselineWorld::real
- `src/app/run.rs` builds one `ReportPorts` per run from `ports.repo`, `ports.files` and `process.clock`. `BaselineWorld::real(ports, report_ports: &ReportPorts)` stores the reference in `report_ports` and has no separate clock field.
- Allocate distinct empty temporary repositories: `tests/world/baseline_world_real.rs::make_folder_creates_distinct_empty_git_folders`
- Create parents and preserve contents: `tests/world/baseline_world_real.rs::write_file_creates_parents_and_writes_text`
- Remove populated case folder: `tests/world/baseline_world_real.rs::remove_folder_removes_everything`
- Resolve known set: `tests/world/baseline_world_real.rs::rules_of_resolves_and_rejects_sets`
- Reject unknown set: `tests/world/baseline_world_real.rs::rules_of_resolves_and_rejects_sets`
- Default selection uses ready sets: `tests/world/baseline_world_real.rs::real_sets_default_reads_ready_only`
- Commit case base and run change rule: `tests/world/baseline_change_real.rs::baseline_change_real_holds_test_ratio_against_each_base`
- Parent creation failure propagated: `src/app/integration/baseline_world_real_tests.rs::baseline_io_failures` (`blocked parent`)
- File write failure propagated: `src/app/integration/baseline_world_real_tests.rs::baseline_io_failures` (`directory`)
- Removal failure propagated: `src/app/integration/baseline_world_real_tests.rs::baseline_io_failures` (`missing`)
- Stage failure names git add: `src/app/integration/baseline_world_real_tests.rs::baseline_io_failures` (`stage error`)
- Commit error after staging identifies git commit: `src/app/integration/baseline_world_real_tests.rs::conditions_commit_lock` (`HEAD.lock`)

## canonical_folder
- Existing folder with a parent segment resolves to its canonical path: `src/app/integration/canonical_folder_tests.rs::canonical_folder_rows` (`existing folder with parent segment`)
- Missing folder reports the original argument and I/O error: `src/app/integration/canonical_folder_tests.rs::canonical_folder_rows` (`missing folder names the original argument and error`)

## carry
- Apply continuation once: `src/app/carry_tests.rs::carry_rows` (`read`)
- Propagate absence without continuation: `src/app/carry_tests.rs::carry_rows` (`missing`)
- Preserve refusal without continuation: `src/app/carry_tests.rs::carry_rows` (`not read`)

## case_path
- Join simple name: `src/app/case_path_tests.rs::case_path_rows` (`a.py`)
- Join backslash components: `src/app/case_path_tests.rs::case_path_rows` (`src\a.rs`)
- Skip dots and empty parts: `src/app/case_path_tests.rs::case_path_rows` (`src//./a.rs`)
- Dot stays at folder: `src/app/case_path_tests.rs::case_path_rows` (`.`)
- Trailing separator with no components stays at folder: `src/app/case_path_tests.rs::case_path_rows` (`./`)
- Propagate traversal error: `src/app/case_path_tests.rs::case_path_rows` (`../escape.py`)

## case_rel_path
- Reject slash root: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`/etc/x`)
- Reject backslash root: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`\x`)
- Reject drive relative: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`C:x`)
- Reject rooted lowercase drive: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`c:\x`)
- Reject lone parent: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`..`)
- Reject leading parent: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`../escape.py`)
- Reject interior parents: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`a/../../b`)
- Reject backslash traversal: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`a\..\b`)
- Reject empty name: `src/app/case_rel_path_tests.rs::case_rel_path_rows`
- Keep simple name: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`a.py`)
- Preserve slash components: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`src/a.rs`)
- Normalize backslashes: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`src\a.rs`)
- Remove leading dot: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`./a.py`)
- Collapse separators and dots: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`src//./a.rs`)
- Dot gives empty text: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`.`)
- Embedded dots allowed: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`a..b.py`)
- Colon after longer prefix allowed: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`ab:c.rs`)
- Only alphabetic drives forbidden: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`1:x`)

## case_rule
- Use failing values and clear not-applicable: `src/app/case_rule_tests.rs::case_rule_rows` (`failing case adds a param the rule lacks`)
- Overlay values while keeping other defaults: `src/app/case_rule_tests.rs::case_rule_rows` (`case wins on a shared key, the rule's other key kept`)
- Use passing values: `src/app/case_rule_tests.rs::case_rule_rows` (`passing case uses passing_params`)
- List all missing names: `src/app/case_rule_tests.rs::case_rule_rows` (`two required params, the case gives neither`)
- Require case value despite default: `src/app/case_rule_tests.rs::case_rule_rows` (`a default in the rule's params does not satisfy a required param`)
- Keep defaults and clear not-applicable: `src/app/case_rule_tests.rs::case_rule_rows` (`no required params, no case params`)

## char_count
- Empty text counts zero: `src/app/char_count_tests.rs::char_count_counts_scalar_values`
- Count ASCII scalars: `src/app/char_count_tests.rs::char_count_counts_scalar_values` (`abc`)
- Multibyte scalar counts once: `src/app/char_count_tests.rs::char_count_counts_scalar_values` (`é`)
- Mixed widths count scalars not bytes: `src/app/char_count_tests.rs::char_count_counts_scalar_values` (`café`)

## check_json
- No base omits base and retains null base_mode: `src/output/check_json_tests.rs::without_a_base_required_fields_are_present_and_base_is_absent`
- Keep serialized report keys without internal record: `src/output/check_json_tests.rs::without_a_base_required_fields_are_present_and_base_is_absent`
- Base serialized in hex: `src/output/check_json_tests.rs::with_a_base_required_fields_include_its_hex_text`
- Add supplied exit and next at top level: `src/output/check_json_tests.rs::exit_and_next_carry_the_values_given`
- Keep finding rule, location and fix: `src/output/check_json_tests.rs::a_findings_fields_come_through`
- Comparison mode preserved: `src/output/check_json_tests.rs::with_a_base_required_fields_include_its_hex_text` (`compare`)
- Added-lines mode preserved: `src/output/check_json_tests.rs::with_a_base_required_fields_include_its_hex_text` (`added_lines`)

## check_report
- Run selected ids and deliver base findings: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`compare: the rules with findings run on the base, their findings reach the compared report`)
- Empty selection skips execution but compares: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`compare with no rule to run on the base: no base run`)
- Comparison carries failed outcome and flag: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`compare where the base run failed: the rule is Failed on the base`)
- Added-line mode passes base to plain builder: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`added lines: the report gets the base, nothing runs on it`)
- No base uses plain builder: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`no base: the report gets none`)
- Forward approvals and no-files and attach ordered skipped entries: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`no base: the report gets none`)
- Plain builder errors propagate: `src/app/run_check_tests.rs::a_report_that_cannot_be_built_is_a_usage_error`
- Compared builder errors propagate: `src/app/integration/check_report_tests.rs::conditions_compared_error` (`outside`)

## check_restore
- Refuse missing backup reference: `src/app/check_restore_tests.rs::check_restore_rows` (`no .old recorded`)
- Refuse absent backup: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, .old gone`)
- Refuse occupied destination: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, settings path back`)
- Block higher priority file: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, higher precedence .ruff.toml`)
- Allow lower priority file: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, lower precedence ruff.toml left`)
- Local conflict wins: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, same-folder .ruff.toml wins over a file between`)
- First intervening file blocks: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, settings files between the rule file and the settings file`)
- Allow clear ancestor restore: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, nothing between`)
- Allow unobstructed rename: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, another settings file left`)
- Hidden settings block cut restore: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, higher precedence .ruff.toml`)
- Plain settings block cut restore: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, higher precedence ruff.toml`)
- Report first conflict: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, both higher precedence files`)
- Type refusal before rank: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, link before higher precedence file`)
- Allow clean project: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, clean`)
- Unparseable text has no confirmed table: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, text that does not parse`)
- Block existing table: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, [tool.ruff] back`)
- Block missing project: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, pyproject gone`)
- Block link: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, pyproject a link`)
- Carry read failure and repair action: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, pyproject unreadable`)

## CheckWorld::real
- `CheckWorld::real(ports, home, report_ports: &ReportPorts)` passes the same reference through both `build_report` and `build_report_compared`. `now` reads `report_ports.clock.wall_secs()`.
- Only regular files exist for discovery: `tests/world/check_world_real.rs::exists_is_true_for_a_file_only`
- Read rules from disk: `tests/world/check_world_real.rs::read_reads_a_rule_file_from_disk`
- Missing repository errors propagate: `tests/world/check_world_real.rs::toplevel_and_rev_parse_of_a_missing_folder_are_errors`
- Empty rules produce no runs: `tests/world/check_world_real.rs::run_rules_of_a_rule_file_with_no_rules_is_empty`
- Count active exceptions: `tests/world/check_world_real.rs::build_report_with_no_base_counts_the_exception_in_force`
- Verify using actual history: `tests/world/approvals_real.rs::author_approver_ignores_case`
- Merge project rules and account for silencers: `tests/world/ruff_settings_merge_real.rs::project_merge_matches_ruff_and_reports_project_only_codes_and_silenced_ignore`
- Detect unread settings: `tests/world/ruff_settings_merge_real.rs::deeper_settings_produce_one_warning_without_changing_findings_or_exit`
- Home and clock supply log destination and time: `tests/world/telemetry_real.rs::merged_history_records_first_parent_root_and_fields`
- Absent variable returns None: `src/app/integration/check_world_real_tests.rs::conditions_absent_variable` (`empty key`)
- Non-UTF-8 value decoded lossily: `src/app/env_text_tests.rs::env_text_reads_the_value_lossily`

## cut_pyproject_facts
- Refusal prevents read: `src/app/cut_pyproject_facts_tests.rs::cut_pyproject_facts_rows` (`refused link`)
- Pass through text: `src/app/cut_pyproject_facts_tests.rs::cut_pyproject_facts_rows` (`read text`)
- Pass through absence: `src/app/cut_pyproject_facts_tests.rs::cut_pyproject_facts_rows` (`missing`)
- Pass through error: `src/app/cut_pyproject_facts_tests.rs::cut_pyproject_facts_rows` (`read error`)

## discover_rule_file
- Resolve relative flag without probes: `src/app/discover_rule_file_tests.rs::the_flag_is_joined_to_cwd_without_asking_git_or_the_disk`
- Absolute flag unchanged: `src/app/discover_rule_file_tests.rs::an_absolute_flag_is_taken_as_given`
- Use top-level tao.toml: `src/app/discover_rule_file_tests.rs::the_file_at_the_repository_top_when_it_exists`
- Reject missing tao.toml even with legacy file: `src/app/discover_rule_file_tests.rs::no_tao_file_at_the_repository_top_though_temperare_toml_is_there`
- Not a working copy names current directory: `src/app/discover_rule_file_tests.rs::outside_a_repository_names_cwd`
- Other failures quote git cause: `src/app/discover_rule_file_tests.rs::any_other_git_error_is_quoted`

## exception_pick
- Empty history not committed: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`no steps`)
- Match whole exception: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`only another reason committed`)
- Absent in parent means added: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`added by the only step`)
- Carry-forward is not addition: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`added, then carried`)
- Last exact addition wins: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`remade from another reason: the newest`)
- Merge-only addition marked merge: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`added in a merge`)
- Held without maker marked merge: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`held, its parent holding it too`)

## exception_verdict
- Author verifies without signature: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`made by the approver`)
- Report mismatch: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`made by another author`)
- Merge reason without verification: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`made in a merge`)
- Malformed approval rejected: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`approved names no email`)
- Verify signer on introducing commit: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`signed by the approver`)
- Unsigned commit refused: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`unsigned`)
- Uncommitted skips signature: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`not committed asks no signature`)
- Propagate signature error: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`the signature cannot be read`)

## exit_code
- Quality error exits 1: `src/output/exit_code_tests.rs::a_quality_error_alone_is_1`
- Failure exits 5: `src/output/exit_code_tests.rs::a_failed_engine_alone_is_5`
- Unavailable exits 3: `src/output/exit_code_tests.rs::a_not_available_rule_alone_is_3`
- Security error exits 4: `src/output/exit_code_tests.rs::a_security_error_alone_is_4`
- Empty exits 0: `src/output/exit_code_tests.rs::an_empty_report_is_0`
- Quality beats failure: `src/output/exit_code_tests.rs::a_quality_error_outranks_a_failed_engine`
- Failure beats unavailable: `src/output/exit_code_tests.rs::a_failed_engine_outranks_a_not_available_rule`
- Unavailable beats security: `src/output/exit_code_tests.rs::a_not_available_rule_outranks_a_security_error`
- Quality warning does not mask security error: `src/output/exit_code_tests.rs::a_security_error_with_a_quality_warning_is_4`
- Security warning exits 0: `src/output/exit_code_tests.rs::a_security_warning_alone_is_0`
- Quality warning exits 0: `src/output/exit_code_tests.rs::a_quality_warning_alone_is_0`
- Uncovered paths rank below all errors: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4`
- Quality watch ignores stale error count: `src/output/exit_code_tests.rs::an_empty_report_is_0` (`watch Quality with stale counts`)
- Security watch ignores stale error count: `src/output/exit_code_tests.rs::an_empty_report_is_0` (`watch Security with stale counts`)
- Uncovered alone exits 6: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`covers nothing alone`)
- Quality beats uncovered: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`quality error`)
- Failure beats uncovered: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`failed engine`)
- Unavailable beats uncovered: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`not available rule`)
- Security beats uncovered: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`security error`)
- Warnings leave uncovered at 6: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`only warnings`)

## failed_tails
- No failures yield empty text: `src/output/failed_tails_tests.rs::no_failed_rule_is_the_empty_string`
- Use engine name, indent every line and terminate last line: `src/output/failed_tails_tests.rs::a_two_line_tail_is_a_head_line_then_each_line_indented`
- Mark empty tail on header: `src/output/failed_tails_tests.rs::an_empty_tail_says_empty_on_the_head_line`
- Preserve report order across mixed tails: `src/output/failed_tails_tests.rs::two_failed_rules_come_in_report_order`

## file_bytes_at_pick
- No parent skips lookup and differing bytes are held: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`root`)
- Equal parent bytes do not introduce change: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`parent unchanged`)
- Step lookup failure propagates: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`step error`)
- Parent failure propagates: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`parent error`)
- Base failure propagates: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`base error`)
- Changed bytes identify introducing step: `tests/world/approvals_real.rs::edited_ast_grep_file_names_its_commit`

## file_bytes_loosenings
- Report changed external check: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML edited`)
- Skip identical bytes: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML unchanged`)
- Report deletion: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML gone now`)
- Report new file: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML new now`)
- Ignore absent pair: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML missing on both sides`)
- Skip renamed check: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`check moved to another file`)
- Skip embedded check: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`a set's YAML`)
- Skip newly embedded check: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`now embedded`)
- Other engines do not name YAML: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`not ast-grep`)
- Report altered same-path config: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`config edited`)
- Skip unchanged config: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`config unchanged`)
- Skip removed reference: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`config only at the base`)
- Skip changed reference: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`config moved`)
- Check precedes config: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`both files edited: check then config`)
- Ignore removed rule: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`rule gone now`)
- Preserve base order: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`in the base's order`)
- Name rule and path on blob failure: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`git cannot read the base`)
- Absolute resolution failure is usage error: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`top error`)
- Read relative and report original: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`absolute check inside`)
- Reject external file: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`absolute check outside`)
- Windows drive-relative names require containment: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`C:x`)

## file_bytes_pick
- Empty history has no commit: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`no steps`)
- Changed bytes identify maker: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed by the only step`)
- Unchanged descendant not maker: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed, then carried`)
- Last maker wins: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed twice: the newest`)
- Deletion counts: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`deleted by the only step`)
- Parentless difference only held: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`a step with no parent`)
- Merge not plain maker: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed in a merge`)
- Unchanged from base not committed: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`untouched by every step`)
- Reversion counts: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed and changed back: the newest change`)

## find_ruff_settings
- Do not search outside repository: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`a folder outside the top finds nothing`)
- Absent candidates give none: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`empty tree`)
- Ignore scalar tool.ruff: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`non-table ruff`)
- Parse local standalone settings: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`ruff.toml in the folder`)
- Extract table and retain original text: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`pyproject.toml with tool.ruff gives its tool.ruff table`)
- Track ancestor distance: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`two folders up`)
- Name all additional candidates in order: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`two folders up, with ruff.toml and pyproject.toml's tool.ruff beside .ruff.toml`)
- Unrelated project does not conflict: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`a pyproject.toml without tool.ruff beside ruff.toml is not a settings file`)
- Reject invalid bytes: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`ruff.toml not UTF-8`)
- Report first syntax error line: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`ruff.toml not TOML`)
- Invalid project blocks ascent: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`pyproject.toml not TOML stops the search`)
- First unreadable candidate names cause: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable .ruff.toml before readable ruff.toml`)
- Uncertain project blocks ascent: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable deeper pyproject before top settings`)
- Unreadable later file conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable later ruff.toml beside found .ruff.toml`)
- Unreadable later project conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable later pyproject.toml beside found ruff.toml`)
- Unreadable ancestor conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable settings above found folder`)
- Malformed later project conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`invalid pyproject beside found ruff.toml`)
- Malformed later standalone conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`invalid ruff.toml beside found .ruff.toml`)

## first_parent_root
- Root is HEAD: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 0, only HEAD`)
- Immediate parent root: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 1`)
- Two generations: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 2`)
- Between doubling probes: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 3`)
- Exact doubling boundary: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 8, a power of two`)
- Beyond doubling boundary: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 9, one past it`)
- Deep history in 17 probes: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 221, a line of 222 commits`)
- Absent HEAD returns none: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`HEAD names no commit`)
- HEAD failure aborts: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`HEAD read error`)
- Expansion failure aborts: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`git fails at HEAD~4`)
- Bisection failure aborts: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`bisect read error`)
- Doubling overflow aborts: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth overflow`)

## fnv1a_64
- Empty input yields offset basis: `src/app/fnv1a_64_tests.rs::fnv1a_vectors`
- Single byte vector: `src/app/fnv1a_64_tests.rs::fnv1a_vectors` (`a`)
- Wrapping multibyte vector: `src/app/fnv1a_64_tests.rs::fnv1a_vectors` (`foobar`)

## folder_relative
- Top file gives basename: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`same folder`)
- Descendant uses slashes: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`file below folder`)
- Traverse common ancestor: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`folder is a subfolder`)
- Remove shared subfolder: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`folder is a subfolder, file in it`)
- Reject outside: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`file outside top`)
- Reject ancestor: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`file above top`)
- Require component boundary: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`sibling name prefix`)
- Same path yields dot: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`file is folder`)
- Windows verbatim paths retain components: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`verbatim drive`)
- Reject differing Windows prefixes: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`verbatim top, plain file`)

## gather_state
- No home has no kept facts: `src/app/gather_state_tests.rs::absent_home` (`unset`)
- Empty home has no kept facts: `src/app/gather_state_tests.rs::absent_home` (`empty`)
- Keep default bounds and installation size: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`populated`)
- Sort telemetry logs and report each: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`populated`)
- Sum key files and report oldest timestamp: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`populated`)
- Missing folders propagate absence and missing config defaults to on: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`empty`)
- Read disabled config: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`off`)
- Reject linked log: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`link`)
- Config failure recorded with recording on: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries` (`bad config`)
- Name refused ancestor: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries` (`blocked`)
- Propagate refusal to descendants: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries` (`blocked imports`)
- Exclude non-jsonl files: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries` (`older log`)
- Ignore non-key and nonregular entries leaving no oldest: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries` (`non-keys`)
- Read imports log: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries` (`imports`)
- Directory enumeration error becomes refusal: `src/app/integration/gather_state_tests.rs::conditions_directory_enumeration` (`sessions`)
- Listing failure shows the folder not read: `src/app/integration/gather_state_tests.rs::listing_fails_not_read`
- Unknown modification time does not erase known oldest: `src/app/integration/gather_state_tests.rs::conditions_unknown_modified` (`unknown.keys`)

## git_blob_at
- Return historical bytes unchanged: `src/app/integration/git_blob_at_tests.rs::history_reads` (`binary`)
- Missing file gives None: `src/app/integration/git_blob_at_tests.rs::history_reads` (`absent`)
- Propagate repository error: `src/app/integration/git_blob_at_tests.rs::history_reads` (`blob error`)

## git_commit_details
- Preserve commit author and identity: `tests/world/approvals_real.rs::separate_loosenings_name_their_own_commits`
- Propagate failed lookup: `src/app/integration/git_blob_at_tests.rs::history_reads` (`details error`)

## git_commit_signature
- Supply good signer verdict: `tests/world/approvals_real.rs::signed_by_approver_is_verified`
- Supply unsigned verdict: `tests/world/approvals_real.rs::unsigned_is_not_verified`
- Propagate failed lookup: `src/app/integration/git_blob_at_tests.rs::history_reads` (`signature error`)

## git_commits_between
- Exclude base and preserve oldest-first order through head: `src/app/integration/git_blob_at_tests.rs::history_reads` (`order`)
- Equal endpoints yield no commits: `src/app/integration/git_blob_at_tests.rs::history_reads` (`same`)
- Propagate listing failure: `src/app/integration/git_blob_at_tests.rs::history_reads` (`history error`)
- Reject malformed revision returned by history: `src/app/git_commits_between_tests.rs::git_commits_between_rows` (`malformed revision returned by history`)

## git_rev_parse
- Resolve HEAD to commit id: `tests/world/telemetry_real.rs::merged_history_records_first_parent_root_and_fields`
- Unresolved name returns absence: `tests/world/rules_loosened_real.rs::missing_revision_is_an_error`
- Missing folder error propagated: `tests/world/check_world_real.rs::toplevel_and_rev_parse_of_a_missing_folder_are_errors`
- Reject malformed resolved revision: `src/app/git_rev_parse_tests.rs::git_rev_parse_rows` (`malformed resolved revision`)

## git_toplevel
- Normalize working-copy root to native components: `tests/world/rules_world_real.rs::toplevel_of_a_repository_is_native`
- Missing folder returns error: `tests/world/rules_world_real.rs::toplevel_of_a_missing_folder_is_an_error`

## import_done_text
- List new ids and param gains in order: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/ruff.toml`)
- Name kept file and rules without it: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/ruff.toml`)
- Report rename and uncarried settings: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/ruff.toml`)
- Per-file-only gain counts as params: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/.ruff.toml`)
- No exclusions omits warning: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/.ruff.toml`)
- No new rules still lists config and parameter gains: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/pyproject.toml`)
- Cut instead of rename without kept file: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/pyproject.toml`)
- Record path and restore command included: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/pyproject.toml`)

## import_hash
- Empty bytes carry fnv1a64 prefix: `src/app/import_hash_tests.rs::import_hash_rows`
- Lowercase 16-digit single byte vector: `src/app/import_hash_tests.rs::import_hash_rows` (`a`)
- Multiple-byte vector: `src/app/import_hash_tests.rs::import_hash_rows` (`foobar`)

## import_preview_text
- No additions or optional operations leave header and dry-run marker: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`no edits`)
- Indent added blocks in order including unterminated lines: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`rename, with entries not carried`)
- Rename identifies both paths without write or cut: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`rename, with entries not carried`)
- List every uncovered setting in order: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`rename, with entries not carried`)
- Include optional settings write: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`cut, with tao-ruff.toml`)
- Show cut paths and offsets in piece order: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`cut, with tao-ruff.toml`)
- Blank lines stay unindented: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`cut, with tao-ruff.toml`)
- No rename or uncovered lines when absent: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`cut, with tao-ruff.toml`)

## import_record_of
- Rename records old path and hashes for rule and optional config: `src/app/import_record_of_tests.rs::import_record_of_rows` (`/p/ruff.toml`)
- Cut records ordered pieces and hashes for concatenated backup and kept text: `src/app/import_record_of_tests.rs::import_record_of_rows` (`/p/pyproject.toml`)
- Store UTC timestamp, top, rules and settings: `src/app/import_record_of_tests.rs::import_record_of_rows` (`/p/pyproject.toml`)

## import_ruff
- Input problems go to stdout with exit 2: `src/app/integration/import_ruff_tests.rs::import_channels` (`invalid`)
- Write failure goes to stderr with rollback and exit 2: `src/app/integration/import_ruff_tests.rs::import_channels` (`blocked`)
- Success prints record path on stdout and exits zero: `src/app/integration/import_ruff_tests.rs::import_channels` (`success`)
- Plan refusal on stderr leaves files untouched: `src/app/integration/import_restore_tests.rs::rejected_settings_import_refuses_without_changes`
- Preview rename or cut without writes: `src/app/integration/import_restore_tests.rs::dry_run_describes_move_without_changes`
- Read-back problems go to stderr after restoring rules: `src/app/integration/import_ruff_tests.rs::conditions_import_read_back` (`version = 2`)

## imports_path
- Place imports.jsonl under home state folder: `src/app/imports_path_tests.rs::imports_path_is_under_the_state_folder`

## ImportWorld::real
- Real repository and ruff verdict allow successful import: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_import_preserves_findings`
- Import records the passed clock's current seconds: `src/app/integration/run_import_tests.rs::import_world_real_records_the_clock_time`

## judge_case
- Single expected finding holds: `src/app/judge_case_tests.rs::judge_case_rows` (`failing held`)
- No finding breaks failing case: `src/app/judge_case_tests.rs::judge_case_rows` (`failing gave none`)
- Missing line mismatches positive expectation: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, finding with no line, expected line 3`)
- Missing line matches zero: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, finding with no line, expected line 0`)
- Format unnumbered finding without line: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, two findings, one with no line`)
- Reject different line: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, wrong line`)
- Reject different path: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, wrong path`)
- Normalized expected path matches its finding: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, normalized expected path`)
- Refused expected path never matches and is named as written: `src/app/judge_case_tests.rs::judge_case_rows` (`invalid expected path`)
- Reject different rule: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, wrong rule`)
- Reject extra findings: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, two findings, one of them right`)
- Empty passing case holds: `src/app/judge_case_tests.rs::judge_case_rows` (`passing held`)
- Finding breaks passing case: `src/app/judge_case_tests.rs::judge_case_rows` (`passing gave one`)
- Retain reason and availability cause: `src/app/judge_case_tests.rs::judge_case_rows` (`not available`)
- Use exit code and last nonblank stderr: `src/app/judge_case_tests.rs::judge_case_rows` (`failed with a code, stderr's last non-blank line`)
- No exit and no detail: `src/app/judge_case_tests.rs::judge_case_rows` (`failed with no code, empty stderr`)
- Normalize expected path: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, normalized expected path`)
- Unsafe expected path cannot match and displays literally: `src/app/judge_case_tests.rs::judge_case_rows` (`invalid expected path`)

## left_folders
- No observable leftover folder after failure defaults to state folder: `src/app/left_folders_tests.rs::left_folders_rows` (`none left, state folder`)

## leftover_folders_next
- Name one folder and empty-only removal: `src/app/leftover_folders_next_tests.rs::one_folder_is_named_with_the_empty_only_instruction`
- Preserve multiple folder order: `src/app/leftover_folders_next_tests.rs::three_folders_are_named_in_the_given_order`

## log_facts
- Absent log stays missing: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`missing`)
- Non-text log not read: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`invalid UTF-8`)
- Empty log has zero lines and no last entry: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`empty`)
- Blank log has no last entry: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`blank`)
- Invalid tail does not fall back: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`broken tail`)
- Time required: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`missing time`)
- Folder required: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`missing folder`)
- Time must be string: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`numeric time`)
- Folder must be string: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`numeric folder`)
- Skip trailing whitespace but count lines: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`blank tail`)
- Missing older file recorded: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`empty`)
- Refused older file recorded: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`older directory`)
- Record bytes, lines, older length and last fields: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`populated`)
- Refused log not read: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`link`)

## look
- Not found gives missing: `src/app/integration/look_tests.rs::path_kinds` (`absent`)
- Accept regular file metadata: `src/app/integration/look_tests.rs::path_kinds` (`file`)
- Accept directory metadata: `src/app/integration/look_tests.rs::path_kinds` (`folder`)
- Directory refused as file: `src/app/integration/look_tests.rs::path_kinds` (`wrong file`)
- File refused as directory: `src/app/integration/look_tests.rs::path_kinds` (`wrong folder`)
- Other errors give refusal reason: `src/app/integration/look_tests.rs::path_kinds` (`metadata error`)
- Symlink not followed: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`link`)

## loosened_entries
- Missing HEAD refused: `src/app/integration/loosened_entries_tests.rs::head_errors` (`unborn`)
- HEAD read error names base: `src/app/integration/loosened_entries_tests.rs::head_errors` (`missing folder`)
- History failure names revision: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`commits since the base unreadable`)
- Named file failure reaches caller: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rule check file unreadable`)
- Unchanged rule file yields none: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`nothing loosened`)
- Keep rule and ungoverned exception order: `tests/world/rules_loosened_real.rs::rule_and_exception_kinds_in_order`
- Verified exception carries approval and maker: `tests/world/approvals_real.rs::author_approver_ignores_case`
- Unverified exception carries reason without maker: `tests/world/approvals_real.rs::working_tree_exception_is_not_committed`
- Ordinary loosenings have separate authors and no approval: `tests/world/approvals_real.rs::separate_loosenings_name_their_own_commits`
- Changed external check names maker: `tests/world/approvals_real.rs::edited_ast_grep_file_names_its_commit`
- Attribute changed absolute config inside repository: `tests/world/rules_loosened_real.rs::absolute_inside_config_file_is_read`
- Reject absolute outside file: `tests/world/rules_loosened_real.rs::outside_absolute_check_file_is_refused`
- Resolve existing alias before containment check: `tests/world/rules_loosened_real.rs::symlinked_alias_inside_is_read`
- Changed project settings attributed to commit: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`ruff.toml beside the rule file changed`)
- Unchanged settings skipped: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`ruff.toml unchanged`)
- Bare filename uses current directory: `src/app/integration/loosened_entries_tests.rs::conditions_signature_error` (`bare filename`)
- Signature failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_signature_error` (`signature-error`)
- Named file attribution read failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_file_errors` (`named attribution`)
- Ruff top lookup failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_file_errors` (`top`)
- Ruff settings lookup failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_file_errors` (`settings`)
- Ruff attribution failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_file_errors` (`ruff attribution`)
- Missing path resolves through nearest canonical ancestor: `src/app/integration/loosened_entries_tests.rs::conditions_missing_paths` (`nearest`)
- No canonical ancestor preserves supplied path: `src/app/integration/loosened_entries_tests.rs::conditions_missing_paths` (`no ancestor`)

## loosened_json
- No loosening gives count zero and no entries: `tests/world/rules_loosened_real.rs::unchanged_is_not_loosened` (`TIGHT_BASE`)
- Keep path, base, count and ordered kind names: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Include before only when supplied: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Include after only when supplied: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Known attribution includes full commit and author: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Unknown attribution has null who: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Only include supplied reasons: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Only include supplied approvals: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`

## loosened_text
- No loosening gives count zero and no entries: `tests/world/rules_loosened_real.rs::unchanged_is_not_loosened` (`TIGHT_BASE`)
- Ordered entries follow path, base and count: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- Optional before precedes optional after: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- Long commits truncate to twelve characters after author: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- Print reason without author: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- Omit approvals: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- No attribution or reason adds nothing: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order` (`neither`)
- Short commit stays intact and author wins over reason: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order` (`short`)
- Twelve characters stay intact: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order` (`exact`)

## make_folder
- Existing generated folder retries: `src/app/make_folder_tests.rs::make_folder_rows` (`taken name`)
- Other creation failures propagate: `src/app/make_folder_tests.rs::make_folder_rows` (`creation fails`)
- Initialization error removes temporary directory: `src/app/make_folder_tests.rs::make_folder_rows` (`init fails`)

## move_settings
- Standalone settings renamed intact: `src/app/integration/import_restore_tests.rs::import_and_restore_settings`
- Project tables backed up and remainder preserved: `src/app/integration/import_restore_tests.rs::import_and_restore_settings`
- Rename failure identifies destination: `src/app/integration/move_settings_tests.rs::failed_moves` (`rename missing`)
- Backup creation failure preserves existing file: `src/app/integration/move_settings_tests.rs::failed_moves` (`cut occupied`)
- Metadata failure removes new backup: `src/app/integration/move_settings_tests.rs::failed_moves` (`cut missing`)
- Failed replacement after reading mode removes backup: `src/app/integration/move_settings_tests.rs::conditions_cut_replacement` (`pyproject.toml`)

## next_step
- Exit 0 ignores fixes and causes: `src/output/next_step_tests.rs::exit_0_has_nothing_to_do_whatever_the_other_arguments`
- Exit 1 names exception and rule path: `src/output/next_step_tests.rs::exit_1_fixes_the_findings_or_adds_an_exception_to_the_rule_file`
- Exit 2 uses fix: `src/output/next_step_tests.rs::exit_2_gives_the_fix`
- Exit 2 without fix points to error: `src/output/next_step_tests.rs::exit_2_without_a_fix_points_at_the_error`
- Exit 3 names missing engine: `src/output/next_step_tests.rs::exit_3_names_the_engine_to_install`
- Multiple installs in input order: `src/output/next_step_tests.rs::exit_3_names_two_engines_in_the_order_given`
- No entries give generic install advice: `src/output/next_step_tests.rs::exit_3_with_no_entries_speaks_of_the_engines_not_available`
- Ting alone gets no install advice: `src/output/next_step_tests.rs::exit_3_with_only_ting_says_its_checks_are_not_available_yet`
- Ting before engine follows install: `src/output/next_step_tests.rs::exit_3_with_ting_first_installs_the_others_and_says_ting_is_not_available_yet`
- Ting between engines preserves install order: `src/output/next_step_tests.rs::exit_3_with_ting_in_the_middle_keeps_the_others_in_the_order_given`
- Unknown check follows missing engine: `src/output/next_step_tests.rs::next_step_missing_engine_and_unknown_check_combine_into_one_next_step`
- Repeated project cause printed once: `src/output/next_step_tests.rs::exit_3_names_the_same_cause_once`
- Install once then causes then Ting: `src/output/next_step_tests.rs::exit_3_puts_install_then_causes_then_ting`
- Only engine absence warrants install: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path`
- Exit 4 raises security findings: `src/output/next_step_tests.rs::exit_4_raises_the_security_findings`
- Exit 5 uses supplied fix: `src/output/next_step_tests.rs::exit_5_gives_the_base_fix_else_points_at_the_engine_output`
- Exit 5 without fix directs to engine output: `src/output/next_step_tests.rs::exit_5_gives_the_base_fix_else_points_at_the_engine_output`
- Exit 7 falls back to output: `src/output/next_step_tests.rs::unknown_codes_point_at_the_output`
- Maximum exit falls back to output: `src/output/next_step_tests.rs::unknown_codes_point_at_the_output`
- Exit 6 text references uncovered rules and path: `src/output/next_step_tests.rs::next_step_exit_6_names_the_rule_file`
- Exit 6 JSON names covers_nothing and path: `src/output/next_step_tests.rs::next_step_exit_6_under_json_names_covers_nothing_and_the_rule_file`
- Install by cause even with nonstandard wording: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`EngineNotOnPath`)
- Missing helper prints engine and why, not install: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`HelperNotOnPath`)
- Absent classification prints why: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`None`)
- Unknown check alone retains diagnosis: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`UnknownCheck`)
- No Cargo project adds location guidance: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`NoCargoProject`)
- Other cause prints only engine and why before alternative: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`Other`)

## not_read_line
- No completed run suppresses warning: `src/app/not_read_line_tests.rs::not_read_line_rows` (`none completed`)
- Config does not override incomplete run: `src/app/not_read_line_tests.rs::not_read_line_rows` (`none completed with config`)
- No unread settings gives none: `src/app/not_read_line_tests.rs::not_read_line_rows` (`nothing unread`)
- Name unread and config paths: `src/app/not_read_line_tests.rs::not_read_line_rows` (`one unread, one passed`)
- Join unread paths: `src/app/not_read_line_tests.rs::not_read_line_rows` (`two unread`)
- Join passed configs: `src/app/not_read_line_tests.rs::not_read_line_rows` (`two passed: a rule with its own config`)
- Report isolated mode: `src/app/not_read_line_tests.rs::not_read_line_rows` (`none passed`)

## oid_of_revision
- Absent revision stays absent: `src/app/oid_of_revision_tests.rs::revision_answers_become_oids_or_fail` (`none`)
- Parse full id: `src/app/oid_of_revision_tests.rs::revision_answers_become_oids_or_fail` (`40 hex`)
- Short id fails: `src/app/oid_of_revision_tests.rs::revision_answers_become_oids_or_fail` (`short`)
- Invalid digits fail: `src/app/oid_of_revision_tests.rs::revision_answers_become_oids_or_fail` (`non-hex`)

## only_paths
- No paths selects all: `src/app/only_paths_tests.rs::no_paths_is_the_whole_tree`
- Return relative folder: `src/app/only_paths_tests.rs::a_relative_folder_is_relative_to_the_rule_file_folder`
- Drop trailing slash: `src/app/only_paths_tests.rs::a_trailing_slash_is_removed_from_a_folder`
- Drop leading dot: `src/app/only_paths_tests.rs::a_leading_dot_is_removed_from_a_folder`
- Dot at root selects all: `src/app/only_paths_tests.rs::dot_alone_at_the_rule_file_folder_is_the_whole_tree`
- Parent resolving to root selects all: `src/app/only_paths_tests.rs::parent_from_a_subfolder_is_the_whole_tree`
- Preserve order from cwd: `src/app/only_paths_tests.rs::relative_paths_are_taken_from_cwd_in_the_order_given`
- Normalize dot components lexically: `src/app/only_paths_tests.rs::dot_and_dot_dot_are_resolved_without_the_disk`
- Normalize rule folder: `src/app/only_paths_tests.rs::the_folder_is_normalised_too`
- Relativize absolute descendant: `src/app/only_paths_tests.rs::an_absolute_path_inside_the_folder_stays_as_given`
- Reject outside path: `src/app/only_paths_tests.rs::a_path_outside_the_folder_is_a_usage_error`
- Require component prefix: `src/app/only_paths_tests.rs::a_sibling_folder_sharing_a_name_prefix_is_outside`
- Root argument selects all: `src/app/only_paths_tests.rs::the_folder_itself_is_the_whole_tree`
- Reject non-UTF-8 component: `src/app/only_paths_tests.rs::a_path_that_is_not_utf8_is_a_usage_error`
- Validate all before accepting whole tree: `src/app/only_paths_tests.rs::a_path_outside_beside_the_folder_itself_is_still_a_usage_error`

## outside_copy_next
- Name bin folder to run external uninstaller from: `src/app/outside_copy_next_tests.rs::it_names_the_bin_folder_to_copy_cctao_exe_out_of`

## parse_rule_file_at
- Parse the text with the path's parent as folder: `src/app/parse_rule_file_at_tests.rs::parse_rule_file_at_rows` (`nested`)
- Bare filename uses current directory: `src/app/parse_rule_file_at_tests.rs::parse_rule_file_at_rows` (`bare`)
- Missing file is one problem at 0:0 with the read error: `src/app/parse_rule_file_at_tests.rs::parse_rule_file_at_rows` (`missing`)
- Text that is not UTF-8 is one problem at 0:0: `src/app/parse_rule_file_at_tests.rs::parse_rule_file_at_rows` (`not utf8`)
- Host's read error text: `src/app/integration/parse_rule_file_at_tests.rs::parse_rule_file_at_disk_rows` (`missing`, `invalid utf8`, `directory`, `permission denied`)

## pick_commit
- Empty history not committed: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`no steps`)
- No holder not committed: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`no step holds it`)
- Return plain introducing index: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`the only step made it`)
- Skip carrier: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`made, then carried`)
- Last maker wins: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`made twice: the newest`)
- Ignore newer merge: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`a merge made it after a plain commit`)
- Only merge gives merge verdict: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`only a merge made it`)
- Held without maker gives merge verdict: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`held but made by none`)

## plan_import
- Reject linked rule file: `src/app/integration/import_restore_tests.rs::import_refuses_symlinked_rule_file`
- Reject linked settings: `src/app/integration/import_restore_tests.rs::import_refuses_symlinked_pyproject`
- No in-repository settings refused: `src/app/integration/import_restore_tests.rs::import_refusals_leave_files_unchanged` (`above top`)
- Occupied backup refused: `src/app/integration/import_restore_tests.rs::import_refusals_leave_files_unchanged` (`old taken`)
- Refuse moving referenced config: `src/app/integration/import_restore_tests.rs::import_refusals_leave_files_unchanged` (`config names settings`)
- Reject conflicting settings: `src/app/integration/import_restore_tests.rs::import_refuses_other_settings_the_search_reaches_next`
- Include rejection cause: `src/app/integration/import_restore_tests.rs::rejected_settings_import_refuses_without_changes`
- Include unavailable ruff cause: `src/app/integration/import_restore_tests.rs::not_run_settings_import_refuses_without_changes`
- Parent settings produce kept config beside rules: `src/app/integration/import_restore_tests.rs::import_finds_parent_settings_and_preserves_other_config`
- Standalone gets .old: `src/app/integration/import_restore_tests.rs::import_and_restore_settings`
- Project tables get .ruff.old: `src/app/integration/import_restore_tests.rs::import_and_restore_settings`
- No kept config for selectors alone: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`selectors only`)
- Occupied kept config refused: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`occupied`)
- Malformed selector names key: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`selector type`)
- Conflicting rule id refused: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`id conflict`)
- Rule read failure identifies path: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`read rules`)
- Invalid edited TOML refused: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`edit rules`)
- Uncuttable inline settings refused: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`inline`)

## ports_of
- Ports read the supplied environment per command: `src/app/ports_of_tests.rs::ports_of_uses_the_supplied_environment_per_command`

## problem_line
- Path, line, column, problem and fix with two-space separators and no newline: `src/output/problem_line_tests.rs::file_line_col_then_what_and_fix_two_spaces_apart`
- Absent position prints 0:0: `src/output/problem_line_tests.rs::a_problem_with_no_position_prints_zero_zero`

## problems_json
- Keep file and ordered line, column, what and fix objects: `src/output/problems_json_tests.rs::problems_in_order_with_their_fields`
- No problems give empty array: `src/output/problems_json_tests.rs::no_problems_is_an_empty_list`

## put_tables_back
- Cut file gone after preflight names path with NotFound: `src/app/put_tables_back_tests.rs::put_tables_back_rows` (`gone`)
- Cut file reread fails after preflight: `src/app/put_tables_back_tests.rs::put_tables_back_rows` (`unreadable`)

## read_base_rule_file
- Resolve revision in rule folder and parse named blob: `src/app/read_base_rule_file_tests.rs::loosened_base_is_asked_of_git_in_the_folder_and_parsed`
- Reject leading dash before git: `src/app/read_base_rule_file_tests.rs::a_rule_file_name_starting_with_a_dash_is_refused_before_git_is_asked`
- Refuse non-UTF-8 name with --loosened remedy: `src/app/integration/approval_check_of_tests.rs::invalid_rule_names`
- Unknown revision refused: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rev names nothing`)
- Propagate resolution failure: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rev_parse git error`)
- Propagate blob failure: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`blob_at git error`)
- Missing base file refused: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`blob missing`)
- Refuse invalid bytes with --loosened remedy: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`not UTF-8`)
- Label base problems with revision: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`base problems`)
- Bare filename uses current directory: `src/app/integration/read_base_rule_file_tests.rs::conditions_bare_base_path` (`tao.toml`)

## read_history
- Equal endpoints give no steps: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files`
- A missing parent file leaves the current file usable: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files` (`missing parent`)
- Invalid UTF-8 produces no current file but keeps the valid parent: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files` (`invalid utf8`)
- Invalid TOML schema produces no file: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files` (`invalid rule file`)
- A plain step names its sole parent, id, author and email: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files` (`missing parent`)
- Successive changes keep their own author and commit: `tests/world/approvals_real.rs::separate_loosenings_name_their_own_commits`
- A merge does not take credit for the side branch change: `tests/world/approvals_real.rs::side_branch_exception_names_its_own_commit`
- Listing commits fails the comparison: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`commits since the base unreadable`)
- Root commit has no parent or parent file; not a merge: `src/app/integration/read_history_tests.rs::conditions_history_cache` (`root`)
- Shared parent file is fetched once: `src/app/integration/read_history_tests.rs::conditions_history_cache` (`shared parent`)
- Commit detail error propagates: `src/app/integration/read_history_tests.rs::conditions_history_errors` (`details`)
- Invalid parent revision propagates: `src/app/integration/read_history_tests.rs::conditions_history_errors` (`bad-parent`)
- Parent blob error propagates: `src/app/integration/read_history_tests.rs::conditions_history_errors` (`parent blob`)
- Current blob error propagates: `src/app/integration/read_history_tests.rs::conditions_history_errors` (`current blob`)

## read_imports
- Missing record gives no imports: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`missing`)
- Non-UTF-8 record error names its path: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`invalid bytes`)
- Directory at the record is refused: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`directory`)
- Open record can be restored; closed record cannot be restored again: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`ruff.toml`)

## record_by_hand_next
- No remaining folders names just the record: `src/app/record_by_hand_next_tests.rs::record_and_remaining_folders_are_named_in_the_given_order` (`[]`)
- One remaining folder includes the empty-only instruction: `src/app/record_by_hand_next_tests.rs::record_and_remaining_folders_are_named_in_the_given_order` (`/h/.local`)
- Multiple folders follow the record in given order: `src/app/record_by_hand_next_tests.rs::record_and_remaining_folders_are_named_in_the_given_order` (`/h/.local/state/cctao, /h/.local`)

## regular_file_refusal
- Missing path is allowed: `src/app/integration/regular_file_refusal_tests.rs::refusal_names_the_obstruction` (`missing`)
- Regular file is allowed: `src/app/integration/regular_file_refusal_tests.rs::refusal_names_the_obstruction` (`plain`)
- Directory refusal names the path: `src/app/integration/regular_file_refusal_tests.rs::refusal_names_the_obstruction` (`.`)
- Metadata failure other than missing names the path: `src/app/integration/regular_file_refusal_tests.rs::refusal_names_the_obstruction` (`plain/child`)
- Link refusal leaves the target alone: `src/app/integration/import_restore_tests.rs::import_refuses_symlinked_rule_file`

## report_engines
- Empty input produces no entries: `src/app/report_engines_tests.rs::report_engines_tested_rows`
- Newer version is untested: `src/app/report_engines_tests.rs::report_engines_tested_rows` (`0.18.0`)
- Older version is untested: `src/app/report_engines_tests.rs::report_engines_tested_rows` (`0.16.0`)
- Tested line is marked tested: `src/app/report_engines_tests.rs::report_engines_tested_rows` (`0.17.4`)
- Unreadable version is untested: `src/app/report_engines_tests.rs::report_engines_tested_rows` (`None`)
- Unavailable engine omitted: `src/app/report_engines_tests.rs::an_engine_not_found_here_is_left_out`
- No version probe means no entry: `src/app/report_engines_tests.rs::tessera_is_left_out_even_when_found_as_it_has_no_version_probe`
- Retained engines stay in input order: `src/app/report_engines_tests.rs::the_first_use_order_is_kept`

## resolve_base
- No base skips git: `src/app/resolve_base_tests.rs::no_base_calls_nothing_and_is_none`
- Resolve from rule file parent and return top with commit: `src/app/resolve_base_tests.rs::a_resolved_base_is_the_top_and_the_commit`
- Outside a working copy names the rule file: `src/app/resolve_base_tests.rs::no_repository_names_the_rule_file`
- Bare name uses dot; top failure preserves git error: `src/app/resolve_base_tests.rs::a_git_failure_finding_the_top_keeps_the_git_error`
- Unresolved revision gives usage guidance: `src/app/resolve_base_tests.rs::a_rev_naming_no_commit_is_a_usage_error`
- Resolution error names revision and git failure: `src/app/resolve_base_tests.rs::a_git_failure_resolving_the_rev_is_a_usage_error`

## restore_facts_of
- Missing original detected: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`missing old`)
- Replacement settings detected: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`new ruff`)
- Higher priority sibling detected: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`new .ruff.toml`)
- Cut settings also check for a sibling: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`cut, new ruff.toml`)
- Directory is not a settings file: `src/app/integration/import_restore_tests.rs::restore_goes_ahead_past_a_folder_at_a_higher_settings_name`
- Settings in intervening folder detected: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`middle folder`)
- Settings beside rules detected: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`rule folder`)
- Intervening pyproject with Ruff detected: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`middle pyproject`)
- Unrelated intervening pyproject ignored: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`pyproject without ruff`)
- Cut file link refused before reading: `src/app/integration/import_restore_tests.rs::restore_refuses_symlinked_pyproject`
- Cut file text read with intervening edits: `src/app/integration/import_restore_tests.rs::restore_changed_pyproject_preserves_edit`
- Missing cut file blocks restore: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`missing`)
- Unreadable text blocks restore: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`invalid bytes`)

## restore_import
- Rename back, remove unchanged generated config, preserve rules and close: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`ruff.toml`)
- Unedited cut file restored exactly and backup removed: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`pyproject.toml`)
- Reinsert tables around later edits and report placement: `src/app/integration/import_restore_tests.rs::restore_changed_pyproject_preserves_edit`
- Changed generated config kept and named: `src/app/integration/import_restore_tests.rs::restore_keeps_changed_tao_ruff`
- Preflight failure changes nothing: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`new ruff`)
- Unrecorded config left alone: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`unrecorded config`)
- Cut backup removal error names backup: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`old directory`)
- Close failure names record after restore: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`blocked close`)
- Rename fails after preflight: `src/app/integration/restore_import_tests.rs::conditions_restore_read_only` (`rename`)
- Mode lookup or temporary replacement fails: `src/app/integration/restore_import_tests.rs::conditions_restore_read_only` (`replace`)
- Unchanged generated config removal fails: `src/app/integration/restore_import_tests.rs::conditions_restore_read_only` (`remove`)

## restore_open_imports
- Missing record succeeds: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`missing`)
- Unreadable record stops restore: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`invalid bytes`)
- Restores open import: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`restore`)
- Unrelated pyproject untouched: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`restore with pyproject`)
- Gone project skipped and named: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`project gone`)
- Refusal names project and prevents uninstall: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`refused`)

## ruff_config_naming
- a rule naming the file: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`a rule naming the file`)
- a rule naming another file: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`a rule naming another file`)
- a rule with no config: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`a rule with no config`)
- ./ruff.toml counts: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`./ruff.toml counts`)
- sub/../ruff.toml counts: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`sub/../ruff.toml counts`)
- ../ruff.toml names the folder above: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`../ruff.toml names the folder above`)
- a file in a subfolder: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`a file in a subfolder`)
- another engine's config is not counted: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`another engine's config is not counted`)
- rules, then not-applicable rules: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`rules, then not-applicable rules`)

## ruff_not_read_at
- Unresolvable folder yields an empty report: `src/app/integration/ruff_not_read_at_tests.rs::missing_rule_folder_gives_no_settings_report_even_for_a_completed_run`
- Completed run names unread file and passed config relative to repository: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_warns_with_config`
- Isolated run names unread file without passed config: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_warns_when_isolated`
- No completed run produces no warning: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_no_line_when_no_run_completed`
- Canonicalization failure after settings lookup falls back to joined paths: `src/app/integration/ruff_settings_fallback_tests.rs::conditions_ruff_fallbacks` (`missing top`)
- Unread settings enumeration failure defaults to empty: `src/app/integration/ruff_settings_fallback_tests.rs::conditions_ruff_fallbacks` (`not git`)

## ruff_runs_failed
- ruff with findings: failed with the why, findings dropped: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff with findings: failed with the why, findings dropped`)
- ruff clean: failed with the why: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff clean: failed with the why`)
- another engine's findings: unchanged: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`another engine's findings: unchanged`)
- ruff failed: unchanged: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff failed: unchanged`)
- ruff not available: unchanged: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff not available: unchanged`)
- ruff with no files: unchanged: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff with no files: unchanged`)

## ruff_settings_after
- later ruff.toml beside .ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`later ruff.toml beside .ruff.toml`)
- earlier .ruff.toml beside ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`earlier .ruff.toml beside ruff.toml`)
- pyproject with tool.ruff beside ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`pyproject with tool.ruff beside ruff.toml`)
- pyproject without tool.ruff beside ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`pyproject without tool.ruff beside ruff.toml`)
- unreadable pyproject beside ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`unreadable pyproject beside ruff.toml`)
- a file in a folder above: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`a file in a folder above`)
- a file above the top: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`a file above the top`)
- found at the top, nothing else: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`found at the top, nothing else`)
- found outside the top: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`found outside the top`)
- several, in search order: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`several, in search order`)

## ruff_settings_between
- rules folder is the settings folder: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`rules folder is the settings folder`)
- rules folder elsewhere: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`rules folder elsewhere`)
- ruff.toml in the rule file's own folder: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`ruff.toml in the rule file's own folder`)
- ruff.toml in a middle folder: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`ruff.toml in a middle folder`)
- pyproject.toml with tool.ruff: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`pyproject.toml with tool.ruff`)
- pyproject.toml without tool.ruff: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`pyproject.toml without tool.ruff`)
- pyproject.toml that cannot be read: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`pyproject.toml that cannot be read`)
- a file in the settings folder is not named: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`a file in the settings folder is not named`)
- several, nearest folder first, names in order: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`several, nearest folder first, names in order`)

## ruff_settings_bytes
- ruff.toml whole: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`ruff.toml whole`)
- .ruff.toml whole: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`.ruff.toml whole`)
- missing file: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`missing file`)
- missing pyproject: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`missing pyproject`)
- pyproject without ruff: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`pyproject without ruff`)
- pyproject: the ruff tables joined: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`pyproject: the ruff tables joined`)
- pyproject that does not parse: whole: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`pyproject that does not parse: whole`)
- pyproject not UTF-8: whole: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`pyproject not UTF-8: whole`)
- a name only ending in pyproject.toml: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`a name only ending in pyproject.toml`)

## ruff_settings_loosenings
- Base read failure propagates: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`base read error`)
- ruff.toml changed: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`ruff.toml changed`)
- ruff.toml unchanged: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`ruff.toml unchanged`)
- no settings on either side: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`no settings on either side`)
- pyproject changed outside tool.ruff: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`pyproject changed outside tool.ruff`)
- pyproject changed inside tool.ruff: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`pyproject changed inside tool.ruff`)
- settings in a parent folder: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`settings in a parent folder`)
- a pyproject that does not parse counts whole: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`a pyproject that does not parse counts whole`)
- a nearer file now: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`a nearer file now`)
- moved to ruff.toml.old as an import does: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`moved to ruff.toml.old as an import does`)
- a non-ruff rule: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`a non-ruff rule`)
- a rule only in now: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`a rule only in now`)
- in now's order: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`in now's order`)
- already listed through its config: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`already listed through its config`)
- another file listed through its config: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`another file listed through its config`)

## ruff_settings_search
- ruff.toml in the folder: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`ruff.toml in the folder`)
- .ruff.toml before ruff.toml and pyproject.toml: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`.ruff.toml before ruff.toml and pyproject.toml`)
- ruff.toml before pyproject.toml: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`ruff.toml before pyproject.toml`)
- pyproject.toml with a tool.ruff table: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`pyproject.toml with a tool.ruff table`)
- pyproject.toml without tool.ruff is skipped for the folder above: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`pyproject.toml without tool.ruff is skipped for the folder above`)
- pyproject.toml whose tool.ruff is not a table is skipped: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`pyproject.toml whose tool.ruff is not a table is skipped`)
- a parent folder under the top is found: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`a parent folder under the top is found`)
- the top from two folders down: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`the top from two folders down`)
- never above the top: nothing at or under it: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`never above the top: nothing at or under it`)
- a pyproject.toml that is not TOML stops the search: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`a pyproject.toml that is not TOML stops the search`)
- a pyproject.toml that is not UTF-8 stops the search: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`a pyproject.toml that is not UTF-8 stops the search`)
- First read error stops the search: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_ends_at_the_reads_error`

## ruff_settings_there
- ruff.toml there: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`ruff.toml there`)
- absent: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`absent`)
- pyproject.toml with tool.ruff: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`pyproject.toml with tool.ruff`)
- pyproject.toml without tool.ruff: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`pyproject.toml without tool.ruff`)
- pyproject.toml not TOML: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`pyproject.toml not TOML`)
- unreadable of any name, kept in order: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`unreadable of any name, kept in order`)

## ruff_table_or_unreadable
- Table accepted: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`a tool.ruff table`)
- Project alone rejected: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`[project] only`)
- Invalid encoding counts as unreadable: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`not UTF-8`)
- Parse failure counts as unreadable: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`not TOML`)
- Non-table does not qualify: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`tool.ruff not a table`)

## rule_availability_at
- Resolved folder returns the rule's availability: `src/app/integration/rule_availability_at_tests.rs::rule_availability_at_answers_without_a_path_lookup` (`CARGO_MANIFEST_DIR`)
- Missing folder returns NotAvailable with the resolution error: `src/app/integration/rule_availability_at_tests.rs::rule_availability_at_answers_without_a_path_lookup` (`missing`)

## rule_counts
- order, engine names, absent and empty runs: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`order, engine names, absent and empty runs`)
- a watch rule's run has no count: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`a watch rule's run has no count`)
- shared run with a watch rule first: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`shared run with a watch rule first`)
- shared run of watch rules only: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`shared run of watch rules only`)
- no session counts every run with characters: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`no session counts every run with characters`)
- no session still leaves watch rules out: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`no session still leaves watch rules out`)
- recording off counts nothing, even in a session: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`recording off counts nothing, even in a session`)
- recording off with no session counts nothing and leaves watch rules out: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`recording off with no session counts nothing and leaves watch rules out`)
- Previously seen key suppressed: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`seen`)
- New key returned with its count: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`new`)
- Same-batch duplicate suppressed: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`duplicate`)
- Unkeyable run counted without a key: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`unkeyable`)
- Absent runs and watch rules never keyed: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`absent and watch`)

## rule_file_on_disk
- Read and parse a rule file from disk: `src/app/integration/rule_file_on_disk_tests.rs::rule_file_on_disk_rows`

## rule_file_pick
- no steps: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`no steps`)
- lowered by the only step: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered by the only step`)
- lowered, then carried: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered, then carried`)
- lowered, raised back, lowered again: the newest: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered, raised back, lowered again: the newest`)
- lowered to watch: another loosening: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered to watch: another loosening`)
- lowered in a merge: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered in a merge`)
- held with no rule file at the parent: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`held with no rule file at the parent`)
- lowered to watch, then raised to warning: held, made by none: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered to watch, then raised to warning: held, made by none`)
- no rule file at the step: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`no rule file at the step`)

## rules_json
- File order, rule identity, severity, check and scope fields: `src/output/rules_json_tests.rs::rules_exceptions_and_count_in_file_order`
- Active exceptions keep file order and count without expiry: `src/output/rules_json_tests.rs::rules_exceptions_and_count_in_file_order`
- Project Ruff marker true only for ruff-project: `src/output/rules_json_tests.rs::rules_project_settings_marker_rows`
- Empty lists have zero counts: `src/output/rules_json_tests.rs::an_empty_file_has_empty_lists_and_zero_in_force`
- Use serialized engine name: `src/output/rules_json_tests.rs::engine_takes_its_rule_file_name`
- Available has true and null reason: `src/output/rules_json_tests.rs::each_rule_carries_whether_its_engine_is_available_and_why_not`
- Unavailable has false and rule-specific reason: `src/output/rules_json_tests.rs::each_rule_carries_whether_its_engine_is_available_and_why_not`
- Outside kits keep order separately from kits: `src/output/rules_json_tests.rs::outside_kits_lists_the_rules_outside_kits_in_file_order`
- Keep supplied what: `src/output/rules_json_tests.rs::an_exception_without_what_has_no_what_key_and_one_with_what_keeps_it`
- Omit absent what: `src/output/rules_json_tests.rs::an_exception_without_what_has_no_what_key_and_one_with_what_keeps_it`
- Expired entries move out of active and carry expiry: `src/output/rules_json_tests.rs::an_expired_exception_moves_to_expired_with_its_expires_date`
- Report separate counts: `src/output/rules_json_tests.rs::an_expired_exception_moves_to_expired_with_its_expires_date`
- Count skipped rules and preserve their order, engines and reasons: `src/output/rules_json_tests.rs::not_applicable_lists_the_entries_in_the_given_order_with_their_count`

## rules_not_applicable
- Unrelated flags and reasons omitted: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`nothing listed`)
- several, both kinds, in position order: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`several, both kinds, in position order`)
- an own no-file rule is left out: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`an own no-file rule is left out`)
- a flagged set-aside rule keeps its own reason: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`a flagged set-aside rule keeps its own reason`)
- the first flag for an id counts: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`the first flag for an id counts`)
- a set-aside rule with no reason, its id not tm-: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`a set-aside rule with no reason, its id not tm-`)

## rules_text
- File order with path and rule count: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Empty paths show all files: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Join multiple paths: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Join exclusions after paths: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Show active exceptions with optional what and approval details: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Empty file retains all zero headers: `src/output/rules_text_tests.rs::an_empty_file_prints_every_header_with_zero`
- Use rule-file engine spelling: `src/output/rules_text_tests.rs::engine_names_are_the_rule_file_names`
- Availability follows scope: `src/output/rules_text_tests.rs::each_rule_ends_with_its_engines_availability_after_the_scope`
- Unavailable includes reason: `src/output/rules_text_tests.rs::each_rule_ends_with_its_engines_availability_after_the_scope`
- Outside kits follow kits: `src/output/rules_text_tests.rs::outside_kits_follow_the_kits_and_show_alone_when_there_are_no_kits`
- Outside kits can stand alone: `src/output/rules_text_tests.rs::outside_kits_follow_the_kits_and_show_alone_when_there_are_no_kits`
- Kits alone omit outside kits: `src/output/rules_text_tests.rs::a_rule_with_kits_but_no_outside_kits_prints_no_outside_kits_part`
- Expired follow active with expiry and separate count: `src/output/rules_text_tests.rs::an_expired_exception_is_listed_after_the_ones_in_force_with_its_expires_date`
- Skipped section between rules and exceptions preserves order and reasons: `src/output/rules_text_tests.rs::not_applicable_prints_its_count_then_each_entry_in_the_given_order_between_the_rules_and_the_exceptions`
- Author approval ends report: `src/output/rules_text_tests.rs::the_approvals_line_comes_last_and_names_the_by_word_or_says_not_checked`
- Signature approval ends report: `src/output/rules_text_tests.rs::the_approvals_line_comes_last_and_names_the_by_word_or_says_not_checked`
- Absent approvals marked unchecked: `src/output/rules_text_tests.rs::the_approvals_line_comes_last_and_names_the_by_word_or_says_not_checked`
- Only project Ruff line carries marker: `src/output/rules_text_tests.rs::the_project_ruff_rule_line_ends_with_its_mark_and_no_other_line_does`

## RulesWorld::real
- Only regular files exist for discovery: `tests/world/rules_world_real.rs::exists_is_true_for_a_file_only`
- Reads and parses on-disk rules: `tests/world/rules_world_real.rs::read_reads_a_rule_file_from_disk`
- Absent file reports one problem at line zero: `tests/world/rules_world_real.rs::read_of_a_missing_file_is_one_problem_at_line_zero`
- Returns native git top: `tests/world/rules_world_real.rs::toplevel_of_a_repository_is_native`
- Missing folder reports git error: `tests/world/rules_world_real.rs::toplevel_of_a_missing_folder_is_an_error`
- Reads working bytes without decoding: `src/app/integration/run_loosened_tests.rs::loosened_needs_a_rule_file_before_it_reads_the_base`
- Missing working file gives no bytes: `src/app/integration/run_loosened_tests.rs::loosened_needs_a_rule_file_before_it_reads_the_base`
- Probes installed engine version for warnings: `tests/world/newer_engine_real.rs::rules_warns_once_for_newer_ruff_named_by_two_rules`
- Real no-file decisions reach listing: `tests/world/rules_not_applicable_real.rs::rules_not_applicable_matches_check_and_lists_literal_reasons`
- Revision, blob and history readers attribute committed changes: `tests/world/approvals_real.rs::separate_loosenings_name_their_own_commits`

## run
- Help writes usage and exits zero: `src/app/run_tests.rs::help_prints_the_usage_and_exits_0`
- No arguments selects help: `src/app/run_tests.rs::no_arguments_is_help`
- Command help prints only that command: `src/app/run_tests.rs::command_help_prints_only_its_usage_and_exits_0`
- Version includes workspace version and commit: `src/app/run_tests.rs::version_prints_cctao_the_workspace_version_and_the_commit`
- Parse failure exits two on stderr: `src/app/run_tests.rs::a_usage_error_goes_to_stderr_with_exit_2`
- Bad install arguments stop before host setup: `src/app/run_tests.rs::an_install_usage_error_exits_2_on_stderr_before_any_disk_step`
- Extra uninstall arguments stop before host setup: `src/app/run_tests.rs::an_argument_after_uninstall_exits_2_on_stderr_before_any_disk_step`
- Closed output does not change exit: `src/app/run_tests.rs::a_closed_output_does_not_change_the_exit_code`
- Rules dispatch discovers repository file: `tests/validation/cli_cctao.rs::rules_discovers_repository_file_from_subfolder`
- Check dispatch returns report status: `tests/validation/cli_check.rs::clean_check_exits_zero`
- Baseline dispatch runs built-in cases: `tests/validation/baseline_test_cmd.rs::baseline_test_on_the_built_binary`
- Install dispatch places binary and skill: `tests/validation/install_temp_home.rs::install_y_places_cctao_and_the_skill_and_uninstall_removes_them`
- Uninstall dispatch removes installation: `tests/validation/install_temp_home.rs::install_y_places_cctao_and_the_skill_and_uninstall_removes_them`
- Import dispatch migrates settings: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_import_preserves_findings`
- Install host lookup fails before placement: `src/app/run_tests.rs::a_command_needing_the_home_folder_exits_2_when_none_is_passed`
- Uninstall host lookup fails before removal: `src/app/run_tests.rs::a_command_needing_the_home_folder_exits_2_when_none_is_passed`
- State dispatch uses the passed home: `src/app/integration/state_dispatch_tests.rs::state_dispatch_writes_config_under_the_passed_home`
- Stats dispatch uses the passed home and clock: `src/app/integration/stats_tests.rs::stats_dispatch_reads_the_passed_home_and_clock`

## run_baseline_test
- all hold: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`all hold`)
- one broken and one not available: broken wins: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`one broken and one not available: broken wins`)
- one broken and one not available, as JSON: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`one broken and one not available, as JSON`)
- one not available, none broken: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`one not available, none broken`)
- a set that cannot be read: every set read first, nothing run: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a set that cannot be read: every set read first, nothing run`)
- a set that cannot be read, as JSON: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a set that cannot be read, as JSON`)
- --set of an unknown set: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`--set of an unknown set`)
- a set that cannot be read with no problem: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a set that cannot be read with no problem`)
- the default runs the ready sets only, in order: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`the default runs the ready sets only, in order`)
- --set of a not-ready set runs it: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`--set of a not-ready set runs it`)
- an only_with_base rule whose run on its case's base fails is broken, its change not run: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`an only_with_base rule whose run on its case's base fails is broken, its change not run`)
- each case runs with its own params over the rule's: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`each case runs with its own params over the rule's`)
- --set tests only that set: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`--set tests only that set`)
- a rule whose cases lack a required param is not applicable and is not run: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a rule whose cases lack a required param is not applicable and is not run`)
- a rule whose cases lack a required param, as JSON: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a rule whose cases lack a required param, as JSON`)
- broken beside a not-applicable rule: broken wins: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`broken beside a not-applicable rule: broken wins`)
- not available beside a not-applicable rule: exit 3 with both next parts: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`not available beside a not-applicable rule: exit 3 with both next parts`)
- Newer run warns once: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`0.18.0`)
- Tested run does not warn: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`0.17.4`)
- Older run warns: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`0.16.0`)
- Unreadable version warns: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`None, absent=false`)
- Missing engine does not warn about version: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`None, absent=true`)
- No cases means broken without running: `src/app/run_baseline_test_tests.rs::a_rule_with_no_cases_is_broken_and_runs_nothing`
- Version for engine with empty files and no raw count excluded: `src/app/integration/run_baseline_test_tests.rs::conditions_empty_files_version` (`no count`)

## run_case
- held: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`held`)
- broken run: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`broken run`)
- not available, with the run's cause: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`not available, with the run's cause`)
- a name above the folder: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`a name above the folder`)
- an absolute name, after a file already written: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`an absolute name, after a file already written`)
- a failed write stops the case: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`a failed write stops the case`)
- Creation failure skips run and cleanup: `src/app/run_case_tests.rs::a_folder_that_cannot_be_made_runs_and_removes_nothing`
- Cleanup failure warns without replacing verdict: `src/app/run_case_tests.rs::a_folder_that_cannot_be_removed_is_a_line_on_err_and_keeps_the_verdict`
- No matching rule run is broken: `src/app/integration/run_case_tests.rs::conditions_no_matching_run` (`other`)

## run_change_case
- Missing repository top breaks the case before base id parsing: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`missing repository top`)
- failing: the base holds the passing files, run before the failing files are written and again after: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`failing: the base holds the passing files, run before the failing files are written and again after`)
- passing: the base is the empty folder, run before the passing files are written and again after: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`passing: the base is the empty folder, run before the passing files are written and again after`)
- a run on the base that failed is broken, and the change is not written: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a run on the base that failed is broken, and the change is not written`)
- a run on the base that is not available is broken: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a run on the base that is not available is broken`)
- a base run that holds no run of the rule: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a base run that holds no run of the rule`)
- a run after the change with no findings is judged as it is, with the run's cause: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a run after the change with no findings is judged as it is, with the run's cause`)
- a base that cannot be committed runs nothing: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a base that cannot be committed runs nothing`)
- a folder that cannot be made runs and removes nothing: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a folder that cannot be made runs and removes nothing`)
- Invalid base id breaks comparison: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`passing: the base is the empty folder, run before the passing files are written and again after`)
- Compare filters pre-existing findings: `tests/world/baseline_world_real.rs::run_baseline_test_keeps_only_findings_the_change_brings`
- A change case read through a symlinked case folder is compared against its base at the repository's real top (`Repo::top`), so a finding already on the base is dropped and only the finding the change brings is kept: `tests/world/baseline_world_real.rs::run_baseline_test_keeps_caused_through_a_linked_case_folder` (Unix only)
- On every OS, a change case's folder and its `Repo::top` name the same folder (compared canonically, so git's `C:/...` form passes), and a finding already on the base is dropped while the one the change brings is kept: `tests/world/keep_caused_top_real.rs::run_baseline_test_keeps_caused_through_the_repository_top`
- On Windows the same holds when the case folder is given by its 8.3 short name; a volume with no short names fails this test, naming the folder, rather than skipping it: `tests/world/keep_caused_top_real.rs::run_baseline_test_keeps_caused_through_the_repository_top_by_short_name` (Windows only)
- Passing file write failure prevents base commit: `src/app/integration/run_change_case_tests.rs::conditions_change_failures` (`passing write`)
- Change write failure prevents second run: `src/app/integration/run_change_case_tests.rs::conditions_change_failures` (`change write`)
- Comparison error breaks verdict: `src/app/integration/run_change_case_tests.rs::conditions_change_failures` (`compare`)
- Removal error warns without replacing verdict: `src/app/integration/run_change_case_tests.rs::conditions_change_failures` (`cleanup`)

## run_check
- If a report write or flush fails at the start or partway through, `report_to` writes `cctao: cannot write the report: <error>` to stderr and returns exit 2. Nothing is appended after the failure: no savings log line, no session keys, no telemetry: `src/app/integration/run_check_home_tests.rs::failed_report_appends_neither_savings_nor_telemetry`, `src/app/run_check_tests.rs::json_usage_error_reports_output_failure_after_usage`, `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure`
- Discovery failure gives usage error: `src/app/run_check_tests.rs::outside_a_repository_is_a_usage_error`
- Rule file problems exit two: `src/app/run_check_tests.rs::rule_file_problems_are_listed_with_exit_2`
- Outside path rejected: `src/app/run_check_tests.rs::a_path_outside_the_rule_files_folder_is_a_usage_error`
- Unresolved base stops before engines: `src/app/run_check_tests.rs::a_base_naming_no_commit_is_a_usage_error_before_any_engine_runs`
- No base leaves approvals unchecked: `src/app/run_check_tests.rs::the_approval_check_reaches_the_report_and_its_errors_are_exit_2` (`no base: now's by, nothing checked`)
- Resolved base passes approvals to comparison: `src/app/run_check_tests.rs::the_approval_check_reaches_the_report_and_its_errors_are_exit_2` (`a base: the seam's check as given, to the compared report`)
- Git approval error exits two: `src/app/run_check_tests.rs::the_approval_check_reaches_the_report_and_its_errors_are_exit_2` (`a base, git fails`)
- Base parse problems exit two: `src/app/run_check_tests.rs::the_approval_check_reaches_the_report_and_its_errors_are_exit_2` (`a base whose rule file has problems`)
- Kind limits run to matching rules: `src/app/run_check_tests.rs::kind_security_passes_only_the_security_rules_to_run_rules`
- Paths normalized under rule folder and outcomes forwarded: `src/app/run_check_tests.rs::paths_reach_run_rules_as_paths_under_the_folder_and_outcomes_reach_the_report`
- No-file reasons retain run order: `src/app/run_check_tests.rs::the_rules_with_no_files_reach_the_report_as_rule_and_why_in_run_order`
- Base commit reaches engine and selected report mode: `src/app/run_check_tests.rs::the_base_resolves_at_the_top_and_its_commit_reaches_the_run_and_the_report`
- no project selectors, nothing silenced, nothing unread: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`no project selectors, nothing silenced, nothing unread`)
- project folder cannot be resolved: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`project folder cannot be resolved`)
- ruff-project reaches the run: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`ruff-project reaches the run`)
- --kind security drops ruff-project, no ruff rule asks nothing of ruff: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`--kind security drops ruff-project; no ruff rule asks nothing of ruff`)
- the not-read line on err: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`the not-read line on err`)
- the count's entries reach settings_silenced: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`the count's entries reach settings_silenced`)
- a count that cannot be made fails the ruff rule with the why: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`a count that cannot be made fails the ruff rule with the why`)
- Report failure becomes usage error: `src/app/run_check_tests.rs::a_report_that_cannot_be_built_is_a_usage_error`
- Newer version marked untested and warns on stderr: `src/app/run_check_tests.rs::run_check_newer_engine_rows` (`0.18.0`)
- Tested version stays quiet: `src/app/run_check_tests.rs::run_check_newer_engine_rows` (`0.17.4`)
- Failed base names added-lines alternative and exits five: `src/app/run_check_tests.rs::a_rule_failed_on_the_base_exits_5_and_names_added_lines_next`
- Clean text report exits zero with counts and next step: `src/app/run_check_tests.rs::a_clean_report_is_the_counts_then_nothing_to_do`
- Quality error names rule file and exits one: `src/app/run_check_tests.rs::a_quality_error_exits_1_and_names_the_rule_file`
- Unavailable engine gives install guidance and exit three: `src/app/run_check_tests.rs::an_absent_engine_exits_3_and_names_it`
- Security-only errors exit four: `tests/validation/cli_check.rs::security_error_alone_exits_four`
- Engine failure includes stderr tail and exits five: `src/app/run_check_tests.rs::a_failed_engine_exits_5_with_its_stderr_tail_between_the_counts_and_next`
- JSON report contains exit and next: `src/app/run_check_tests.rs::json_is_one_line_with_the_report_exit_and_next_at_the_top`
- Causes yield per-rule guidance: `src/app/integration/run_check_not_available_tests.rs::mixed_unavailable_entries_each_get_their_own_next_step`
- Invalid config warns without changing report: `src/app/integration/run_check_home_tests.rs::json_unknown_config_key_warns_once_without_changing_the_report_or_exit`
- Zero runs do not create log: `src/app/integration/run_check_home_tests.rs::no_log_is_created_when_no_engine_ran`
- Savings use rule folder, not working directory: `src/app/integration/run_check_home_tests.rs::savings_log_names_rule_file_folder_not_cwd`
- New session keys appended once per distinct input: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file`
- No session logs null without a key store: `src/app/integration/run_check_home_tests.rs::no_session_counts_every_run_and_logs_null`
- Recording disabled skips logs, telemetry and keys but retains findings: `src/app/integration/state_switch_tests.rs::state_off_suppresses_recording_without_changing_findings_or_exit`
- Recording appends one telemetry line under root id: `src/app/integration/run_check_home_tests.rs::a_check_appends_one_telemetry_line_named_after_the_root_and_prints_the_same`
- Watch findings reach telemetry only: `src/app/integration/run_check_home_tests.rs::watch_finding_reaches_telemetry_but_not_output_or_savings`
- Base runs excluded from savings: `src/app/integration/run_check_savings_tests.rs::a_base_run_adds_no_savings_and_no_session_key`
- Savings switch affects text only: `src/app/integration/run_check_savings_tests.rs::the_switch_decides_the_line_and_never_the_count`
- A user rule with no files appears in covers_nothing in both formats and exits 6 with path guidance: `src/app/integration/run_check_covers_nothing_tests.rs::run_check_reports_rules_with_no_files` (`own-scripts`)
- A house rule with no files counts as not applicable with its reason and exits 0: `src/app/integration/run_check_covers_nothing_tests.rs::run_check_reports_rules_with_no_files` (`tm-house-shell`)
- Without a kind filter JSON lists and counts all not-applicable rules: `src/app/integration/run_check_kind_not_applicable_tests.rs::run_check_kind_not_applicable_filters_printed_list_and_count`
- A kind filter restricts both the JSON not-applicable list and its count: `src/app/integration/run_check_kind_not_applicable_tests.rs::run_check_kind_not_applicable_filters_printed_list_and_count`
- JSON includes a found engine even without a corresponding run, with null for its unreadable version: `src/app/integration/run_check_engines_tests.rs::json_prints_each_engine_with_its_version_or_null`
- JSON lists engines in first-use order and warns in that order for old or unreadable versions: `src/app/integration/run_check_engines_tests.rs::json_prints_the_engines_in_first_use_order`
- Text places engine versions immediately before counts and marks unreadable versions unknown and untested: `src/app/integration/run_check_engines_tests.rs::text_prints_the_engines_line_just_before_the_counts_line`
- An absent engine stays in JSON not_available but not engines: `src/app/integration/run_check_engines_tests.rs::json_leaves_an_absent_engine_out_of_engines_while_not_available_carries_it`
- Text omits an absent engine from the engines line without a version warning: `src/app/integration/run_check_engines_tests.rs::text_leaves_an_absent_engine_out_of_the_engines_line`
- An installed engine with an unknown check appears in both JSON engines and not_available on exit 3: `src/app/integration/run_check_engines_tests.rs::json_keeps_a_found_engine_whose_rule_check_it_does_not_know`
- An installed engine with an unknown check remains on the text engines line on exit 3: `src/app/integration/run_check_engines_tests.rs::text_keeps_a_found_engine_whose_rule_check_it_does_not_know`
- Engine metadata counts toward JSON output characters but not baseline, run count or counted entries: `src/app/integration/run_check_engines_tests.rs::engines_leave_the_baseline_runs_and_counted_alone_and_output_counts_the_printed_body`
- With no Cargo project JSON next directs the user to place the rule file inside the project rather than install Clippy: `src/app/integration/run_check_not_available_tests.rs::json_next_explains_clippy_without_a_cargo_project`
- With savings enabled a discovery error stops before engines and the clock, with empty stdout: `src/app/integration/run_check_savings_tests.rs::usage_error_prints_no_savings_line`
- With savings enabled rule file problems print without a savings line before any engine or clock call: `src/app/integration/run_check_savings_tests.rs::rule_file_problems_exit_without_a_savings_line`
- A usage error with a writable home creates no savings log: `src/app/integration/run_check_home_tests.rs::usage_error_creates_no_log`
- Report failure after counted runs emits neither text savings nor JSON saved: `src/app/integration/run_check_home_tests.rs::failed_report_after_counted_runs_has_no_savings_in_either_format`
- Report failure after counted runs writes neither log nor session keys: `src/app/integration/run_check_home_tests.rs::failed_report_after_counted_runs_has_no_savings_in_either_format`
- With no session JSON counts both measured runs in the baseline and keeps the unmeasured entry at zero: `src/app/integration/run_check_savings_tests.rs::no_session_counts_every_run`
- CCTAO_SESSION alone names the session in the log: `src/app/integration/run_check_home_tests.rs::cctao_session_alone_names_the_logged_session`
- CCTAO_SESSION overrides CODETEAM_SESSION for both key storage and logging: `src/app/integration/run_check_home_tests.rs::cctao_session_wins_for_keys_and_log`
- A linked key file leaves its target untouched and repeat checks count the run afresh: `src/app/integration/run_check_home_tests.rs::session_store_link_is_never_followed`
- A shared run with a watch rule counts and logs only the non-watch contribution: `src/app/integration/run_check_home_tests.rs::shared_watch_runs_are_excluded_from_savings` (`watch first, error second`)
- A watch-only shared run produces no savings line, counted entries or log: `src/app/integration/run_check_home_tests.rs::shared_watch_runs_are_excluded_from_savings` (`watch rules only`)
- Switching savings_line off in config preserves the entire JSON saved object: `src/app/integration/run_check_home_tests.rs::disabled_switch_leaves_the_entire_saved_object_unchanged`
- An unknown config key warns once in text mode and leaves the default savings line off: `src/app/integration/run_check_home_tests.rs::unknown_config_key_warns_once_and_keeps_the_default_line_off`
- Invalid TOML warns once with a reason and retains JSON saved after a run: `src/app/integration/run_check_home_tests.rs::json_invalid_toml_warns_once_when_an_engine_ran`
- An unknown config key still warns in JSON mode with zero engine runs: `src/app/integration/run_check_home_tests.rs::json_bad_config_warns_when_no_engine_ran`
- Linked config disabling recording suppresses state writes, text savings and JSON run counts: `src/app/integration/state_link_check_tests.rs::linked_config_controls_checks_and_state_show` (`off`)
- Linked config enabling recording allows state writes, text savings and JSON run counts: `src/app/integration/state_link_check_tests.rs::linked_config_controls_checks_and_state_show` (`on`)
- At the supplied log limit each new check rotates the previous log over the older copy: `src/app/integration/state_bound_tests.rs::state_bound_rotates_savings_and_replaces_the_older_file`
- A linked rotation destination leaves both the savings log and link target intact without failing the check: `src/app/integration/state_bound_tests.rs::state_bound_refuses_rotation_onto_a_link`
- An overfull key file restarts with just the current key at the supplied key limit: `src/app/integration/state_bound_tests.rs::state_bound_restarts_an_overfull_session_keys_file`
- A refused key append leaves idle sessions intact without failing the check: `src/app/integration/state_bound_tests.rs::state_bound_keeps_idle_keys_when_the_keys_append_is_refused`
- A successful key append removes idle peers but keeps recent peers and the current session even when idle: `src/app/integration/state_bound_tests.rs::state_bound_sweeps_only_other_idle_session_keys`
- Rule library and sample reach the JSON finding: `tests/validation/rule_library_sample.rs::a_rule_with_library_and_sample_carries_both_in_its_json_finding` (`use-lib: HouseLog, src/good.py`)
- Rule without library or sample gives null JSON fields: `tests/validation/rule_library_sample.rs::a_rule_with_library_and_sample_carries_both_in_its_json_finding` (`plain: both keys present, both null`)
- Text prints use/see line after the fix: `tests/validation/rule_library_sample.rs::a_rule_with_library_and_sample_prints_its_use_see_line_after_the_fix` (`  use: HouseLog; see src/good.py`)
- Rule without library or sample prints no use/see line: `tests/validation/rule_library_sample.rs::a_rule_with_library_and_sample_prints_its_use_see_line_after_the_fix` (`plain: blank line after its fix`)

## run_import
- Missing rules stops discovery: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`no rules`)
- Outside repository stops restore: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`outside`)
- Missing home refuses restore: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`no home`)
- No matching record succeeds with record path: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`empty`)
- Unreadable record refuses restore: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`blocked`)
- Preview needs no home: `src/app/integration/import_restore_tests.rs::dry_run_without_home`
- Preview describes moves without writing: `src/app/integration/import_restore_tests.rs::dry_run_describes_move_without_changes`
- Explicit rules locate parent settings: `src/app/integration/import_restore_tests.rs::import_finds_parent_settings_and_preserves_other_config`
- Import writes rules and record: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`ruff.toml`)
- Restore selects open import and succeeds: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`pyproject.toml`)
- Restore needs no rule file: `src/app/integration/import_restore_tests.rs::restore_without_rule_file`
- Restore refusal exits one: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`missing old`)
- An existing matching Ruff rule receives tao-ruff.toml without changing its check, severity or fix: `src/app/integration/import_restore_tests.rs::import_existing_rule_receives_settings_config`

## run_install
- Non-UTF-8 path rejected before placement: `tests/install/record.rs::a_home_that_is_not_utf8_refuses_install`
- Newline rejected before placement: `tests/install/uninstall.rs::a_newline_in_home_refuses_install`
- Carriage return rejected before placement: `tests/install/uninstall.rs::a_carriage_return_in_home_refuses_install`
- Interactive selection limits targets: `tests/install/harnesses.rs::interactive_picker_receives_detected_harnesses_and_wires_only_selection`
- No targets in noninteractive mode explains how to wire: `tests/install/harnesses.rs::noninteractive_without_yes_or_targets_wires_nothing_and_explains_how`
- Unsafe state folder prevents installation: `tests/install/state_folders.rs::install_state_file`
- Unreadable record stops placement: `tests/install/record.rs::a_symlink_at_the_record_path_is_refused_and_its_target_untouched`
- Placement succeeds with source bytes: `tests/install/placement.rs::places_executable_with_source_bytes`
- Reinstallation uses prior record: `tests/install/harnesses.rs::reinstall_replaces_what_install_placed`
- Failed placement exits one and removes temporary file: `tests/install/placement.rs::failed_reinstall_cleans_up_the_temporary_file`
- State substitution after placement prevents record write: `tests/install/state_folders.rs::state_race_install_link`
- First record failure names uncovered paths: `tests/install/record.rs::first_install_failed_record_names_every_uncovered_path`
- Reinstall record failure with no additions keeps prior coverage: `tests/install/record.rs::reinstall_failed_record_with_nothing_added_remains_covered`
- Reinstall record failure names new uncovered paths: `tests/install/record.rs::reinstall_failed_record_names_new_skill_paths_as_uncovered`
- Simultaneous application and record failures report the application error first, naming the binary path: `src/app/integration/run_install_tests.rs::conditions_application_error_first`

## run_install::failed
- Path refusal preserves reason and next step with exit one: `src/app/run_install_tests.rs::an_unrecordable_path_refusal_is_written_as_given_and_returns_1`
- Disk failure gets install prefix and retry guidance: `src/app/run_install_tests.rs::a_disk_error_is_written_after_the_prefix_and_returns_1`

## run_install_with
- State changes before directory creation: `src/app/integration/state_swap_install_tests.rs::conditions_state_changes_before_directory_creation`
- State changes immediately after directory creation: `src/app/integration/state_swap_install_tests.rs::conditions_state_changes_immediately_after_directory_creation`

## run_key
- Length-prefixed rule and engine plus ordered file and read paths form stable hexadecimal key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Read relative to rule folder, files before reads: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Changed file changes key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files` (`a.py`)
- Changed extra input changes key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files` (`ruff.toml`)
- Unreadable file suppresses key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files` (`a.py`)
- Unreadable extra input suppresses key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files` (`ruff.toml`)
- Unknown files skip key and all reads: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Unknown additional inputs skip key and all reads: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Known empty lists still produce a key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Moving a path between lists changes the key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`

## run_loosened
- Missing rule file exits two before base lookup: `src/app/integration/run_loosened_tests.rs::loosened_needs_a_rule_file_before_it_reads_the_base`
- rev names nothing: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rev names nothing`)
- rev_parse git error: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rev_parse git error`)
- blob_at git error: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`blob_at git error`)
- blob missing: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`blob missing`)
- not UTF-8: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`not UTF-8`)
- base problems: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`base problems`)
- now problems: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`now problems`)
- commits since the base unreadable: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`commits since the base unreadable`)
- rule check file unreadable: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rule check file unreadable`)
- something loosened: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`something loosened`)
- nothing loosened: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`nothing loosened`)
- Settings preference change named: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`settings_win project to tao`)
- Project config change named: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`ruff.toml beside the rule file changed`)
- Unchanged project settings omitted: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`ruff.toml unchanged`)
- Nonempty JSON lists loosenings with exit one and next step: `tests/world/rules_loosened_real.rs::rule_and_exception_kinds_in_order`
- Empty JSON gives exit zero and nothing to do: `tests/world/rules_loosened_real.rs::unchanged_is_not_loosened`

## run_rules
- Base selects comparison instead of listing: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`something loosened`)
- Discovery failure text stays on stderr: `src/app/run_rules_tests.rs::outside_a_repository_is_an_error_on_stderr_and_nothing_on_stdout`
- Missing rule file also yields JSON error: `src/app/run_rules_tests.rs::a_missing_rule_file_under_json_is_also_an_object_on_stdout`
- Explicit path relative to working directory, top queried once: `src/app/run_rules_tests.rs::the_rules_flag_reads_relative_to_cwd_and_asks_for_the_top_once`
- Explicit rule path works without repository: `tests/validation/cli_cctao.rs::rules_flag_works_outside_a_repository`
- Text lists each problem with exit two: `src/app/run_rules_tests.rs::text_problems_one_line_each_then_the_fix_with_exit_2`
- JSON includes problems and fix with exit two: `src/app/run_rules_tests.rs::json_problems_with_exit_2_and_the_fix`
- Text success ends with next step: `src/app/run_rules_tests.rs::text_lists_the_rules_then_nothing_to_do`
- JSON success prints a single object with exit zero: `src/app/run_rules_tests.rs::json_lists_the_rules_with_exit_0_as_one_object`
- Append marked project rule: `src/app/run_rules_tests.rs::the_project_ruff_rule_is_listed_marked_and_counted_when_the_seam_gives_one` (`project selectors`)
- No project rule if absent: `src/app/run_rules_tests.rs::the_project_ruff_rule_is_listed_marked_and_counted_when_the_seam_gives_one` (`no project selectors`)
- Project lookup error leaves original rules: `src/app/run_rules_tests.rs::the_project_ruff_rule_is_listed_marked_and_counted_when_the_seam_gives_one` (`project folder cannot be resolved`)
- No-file reasons reach not-applicable list: `src/app/run_rules_tests.rs::the_rules_the_no_file_seam_settles_at_top_are_listed_not_applicable_with_its_why`
- Availability is per rule in rule folder: `src/app/run_rules_tests.rs::listing_asks_about_each_rule_in_the_rule_file_folder`
- Unavailable engine still lists successfully without warning: `src/app/run_rules_tests.rs::text_with_an_engine_not_available_still_exits_0_with_nothing_to_do`
- Unavailable JSON lists reason with exit zero: `src/app/run_rules_tests.rs::json_with_an_engine_not_available_still_exits_0_and_says_why`
- Version queried once per installed engine: `src/app/run_rules_tests.rs::listing_warns_once_per_engine_without_changing_output` (`newer text`)
- Warnings leave JSON intact: `src/app/run_rules_tests.rs::listing_warns_once_per_engine_without_changing_output` (`newer json`)
- Expiration includes UTC expiry date: `src/app/run_rules_tests.rs::an_exception_holds_through_its_expires_day_in_utc_and_is_listed_expired_from_the_day_after`

## run_state
- Show text is read-only: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`off, json=false`)
- Show JSON is read-only: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`off, json=true`)
- Missing home refuses switch: `src/app/run_state_tests.rs::switch_requires_home` (`missing`)
- Empty home refuses switch: `src/app/run_state_tests.rs::switch_requires_home` (`empty`)
- Switch off names state folder: `src/app/integration/state_switch_tests.rs::state_off_suppresses_recording_without_changing_findings_or_exit`
- Switch on confirms recording: `src/app/integration/state_switch_tests.rs::state_off_suppresses_recording_without_changing_findings_or_exit`
- Switch keeps unrelated config bytes: `src/app/integration/state_switch_tests.rs::state_switch_preserves_config_bytes_except_the_state_value`
- Write refusal names config and preserves original: `src/app/integration/state_switch_tests.rs::state_switch_refuses_invalid_toml_without_modifying_it`
- Blocked folder named in remedy: `src/app/integration/state_switch_tests.rs::state_switch_names_a_linked_folder_without_writing_through_it`
- Show reads recording off through a config link and names the link rather than its target: `src/app/integration/state_link_check_tests.rs::linked_config_controls_checks_and_state_show` (`off`)
- Switching a linked config exits 2 with the config path and leaves both link and target unchanged: `src/app/integration/state_switch_tests.rs::state_switch_refuses_a_linked_config_without_writing_through_it`

## run_stats
- 7 days: both files, the edge counts: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`7 days: both files, the edge counts`)
- 30 days: everything, most saved first: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`30 days: everything, most saved first`)
- 1 hour: the edge counts: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`1 hour: the edge counts`)
- from 2026-11-30: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`from 2026-11-30`)
- json: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`json`)
- no log: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`no log`)
- no home folder: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`no home folder`)
- bad lines in both files: one count: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`bad lines in both files: one count`)
- Day span overflowing or predating epoch clamps to zero: `src/app/integration/run_stats_tests.rs::conditions_stats_epoch` (`days before epoch`, `days overflow`)
- Hour span overflowing or predating epoch clamps to zero: `src/app/integration/run_stats_tests.rs::conditions_stats_epoch` (`hours before epoch`, `hours overflow`)

## run_uninstall
- Unsafe state folder stops removal: `tests/install/state_folders.rs::uninstall_state_file`
- Open import restored before removal: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`restore`)
- Import restore is stamped with the passed clock: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`restore`)
- Import failure keeps installed files and record: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`refused`)
- No record succeeds without removal: `tests/install/uninstall.rs::uninstall_without_record_succeeds_without_removing_anything`
- Record read refusal preserves target: `tests/install/record.rs::a_symlink_at_the_record_path_is_refused_and_its_target_untouched`
- File removal failure before running binary keeps record: `tests/install/uninstall.rs::a_failed_file_removal_before_the_running_binary_keeps_it_and_the_record`
- Running binary removed once: `tests/install/uninstall.rs::uninstall_run_by_the_placed_binary_removes_it_once`
- Post-binary failure names record and remaining folders: `tests/install/uninstall.rs::a_failed_folder_removal_after_the_running_binary_names_the_record_and_remaining_folders`
- Record removal refusal after running binary names manual cleanup: `tests/install/state_folders.rs::state_race_uninstall_running_link`
- Record removal refusal without running binary gives retry guidance: `tests/install/state_folders.rs::state_race_uninstall_not_running_link`
- Normal removal keeps pre-existing folders: `tests/install/uninstall.rs::uninstall_restores_home_snapshot_and_preserves_preexisting_bin`
- State folder failure names state folder: `tests/install/uninstall.rs::a_failed_state_folder_removal_names_the_state_folder`
- Remaining local folder named after record removal: `tests/install/uninstall.rs::a_failed_local_folder_removal_names_the_remaining_folder`
- Running binary removal fails and requires retry or outside Windows copy: `src/app/integration/run_uninstall_tests.rs::conditions_running_binary_error` (`blocked`)

## run_uninstall::failed
- Kept record error returns one with retry step: `src/app/run_uninstall_tests.rs::with_the_record_kept_it_writes_the_error_and_run_uninstall_again`
- Removed record error returns one with manual cleanup step: `src/app/run_uninstall_tests.rs::with_the_record_removed_it_writes_the_error_and_the_by_hand_step`

## run_uninstall_with
- State changes between reading record and first removal: `src/app/integration/state_swap_uninstall_tests.rs::conditions_state_changes_between_reading_record_and_first_removal`

## saved_json
- Preserve counted order and rule, engine and chars without ran: `src/output/saved_json_tests.rs::savings_contract_emits_counted_rules_in_order_without_ran_and_all_totals`
- Keep run, character, token and percentage totals: `src/output/saved_json_tests.rs::savings_contract_emits_counted_rules_in_order_without_ran_and_all_totals`
- Empty counts give empty array and zero totals: `src/output/saved_json_tests.rs::savings_contract_empty_counts_are_an_empty_array`

## savings_from
- Round both totals down below half: `src/output/savings_from_tests.rs::savings_contract_rounds_character_counts_half_up_for_both_totals`
- Round both totals up at half and above: `src/output/savings_from_tests.rs::savings_contract_rounds_character_counts_half_up_for_both_totals`
- Sum characters before rounding: `src/output/savings_from_tests.rs::savings_contract_sums_run_characters_before_rounding`
- Larger output floors savings and percent at zero: `src/output/savings_from_tests.rs::savings_contract_floors_savings_at_zero_when_output_exceeds_baseline`
- Zero baseline yields zero percent: `src/output/savings_from_tests.rs::savings_contract_zero_baseline_has_zero_percent`
- Positive difference gives saved tokens: `src/output/savings_from_tests.rs::savings_contract_percentage_rounds_down`
- Fractional percentage rounds down: `src/output/savings_from_tests.rs::savings_contract_percentage_rounds_down`
- Count only ran entries even with zero characters: `src/output/savings_from_tests.rs::savings_contract_counts_runs_independently_of_character_totals`
- Keep both character totals: `src/output/savings_from_tests.rs::savings_contract_counts_runs_independently_of_character_totals`
- No counts or output produces all zeros: `src/output/savings_from_tests.rs::savings_contract_empty_counts_and_empty_output_are_all_zero`
- Maximum characters round without overflow: `src/output/savings_from_tests.rs::savings_contract_large_percentage_calculation_does_not_overflow`
- Full savings give 100 percent: `src/output/savings_from_tests.rs::savings_contract_large_percentage_calculation_does_not_overflow`
- Sum exactly at maximum stays representable: `src/output/savings_from_tests.rs::savings_contract_large_percentage_calculation_does_not_overflow` (`exact limit`)
- Sum above maximum saturates: `src/output/savings_from_tests.rs::savings_contract_large_percentage_calculation_does_not_overflow` (`saturates`)

## select_rules
- No kind retains all active rules: `src/app/select_rules_tests.rs::no_kind_keeps_every_rule`
- No kind retains both lists: `src/app/select_rules_tests.rs::no_kind_keeps_both_lists_whole`
- Security selects only security rules: `src/app/select_rules_tests.rs::security_keeps_the_security_rule_alone`
- Quality selects only quality rules: `src/app/select_rules_tests.rs::quality_keeps_the_quality_rule_alone`
- Filtering retains folder, owner and exceptions: `src/app/select_rules_tests.rs::a_kind_keeps_the_folder_owner_and_exceptions`
- Security retains matching inactive rules in order: `src/app/select_rules_tests.rs::security_lists_only_the_security_not_applicable_rules_in_order`
- Quality limits inactive rules too: `src/app/select_rules_tests.rs::quality_lists_only_the_quality_not_applicable_rule`

## serde_name
- String gives unquoted text: `src/output/serde_name_tests.rs::a_json_string_is_its_text`
- Non-string gives empty text: `src/output/serde_name_tests.rs::a_json_number_is_empty`
- Serialization error gives empty text: `src/output/serde_name_tests.rs::an_error_is_empty`

## session_counts
- Session counts first run and changes but not repeats: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file`
- Unknown paths count without storage: `src/app/integration/run_check_home_tests.rs::session_keys_count_each_readable_run_once` (`unknown files`)
- Unreadable input counts without storage: `src/app/integration/run_check_home_tests.rs::session_keys_count_each_readable_run_once` (`missing file`)
- Blocked store counts without storage: `src/app/integration/run_check_home_tests.rs::session_keys_count_each_readable_run_once` (`blocked store`)
- No session counts every run: `src/app/integration/run_check_home_tests.rs::no_session_counts_every_run_and_logs_null`
- Recording off gives zero counts and no keys: `src/app/integration/state_switch_tests.rs::state_off_suppresses_recording_without_changing_findings_or_exit`

## settings_bytes_at
- Missing file gives none: `src/app/integration/settings_bytes_at_tests.rs::settings_bytes_at_reads_files_and_distinguishes_errors` (`absent`)
- Regular file yields original bytes: `src/app/integration/settings_bytes_at_tests.rs::settings_bytes_at_reads_files_and_distinguishes_errors` (`file bytes`)
- Metadata error propagated: `src/app/integration/settings_bytes_at_tests.rs::settings_bytes_at_reads_files_and_distinguishes_errors` (`unreadable path`)
- Regular file read failure is not absence: `src/app/integration/import_restore_tests.rs::import_unreadable_settings_rows` (`higher unreadable file`)

## settings_file_at
- Regular file true: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`file`)
- Directory false: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`folder`)
- Missing false: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`missing`)
- Link to file true: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`link`)
- Dangling link false: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`dangling`)
- Other metadata error preserved: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`file/child`)

## settings_silencers
- Project source maps with path, setting, entry, rule and count: `src/app/settings_silencers_tests.rs::settings_silencers_rows` (`Project`)
- Tao source preserves watch rule and order: `src/app/settings_silencers_tests.rs::settings_silencers_rows` (`Tao`)

## size_text
- Zero bytes: `src/output/size_text_tests.rs::size_text_units` (`0`)
- Small byte count unchanged: `src/output/size_text_tests.rs::size_text_units` (`312`)
- Last byte before KB: `src/output/size_text_tests.rs::size_text_units` (`1023`)
- First KB: `src/output/size_text_tests.rs::size_text_units` (`1024`)
- Round below half KB down: `src/output/size_text_tests.rs::size_text_units` (`1535`)
- Round half KB up: `src/output/size_text_tests.rs::size_text_units` (`1536`)
- Exact whole KB: `src/output/size_text_tests.rs::size_text_units` (`319488`)
- Last KB value rounds to 1024 KB: `src/output/size_text_tests.rs::size_text_units` (`1048575`)
- First MiB shows one decimal: `src/output/size_text_tests.rs::size_text_units` (`1048576`)
- Fractional MiB: `src/output/size_text_tests.rs::size_text_units` (`1572864`)
- Whole MiB keeps trailing zero: `src/output/size_text_tests.rs::size_text_units` (`16777216`)
- Below half tenth rounds down: `src/output/size_text_tests.rs::size_text_units` (`16829644`)
- First byte above half tenth rounds up: `src/output/size_text_tests.rs::size_text_units` (`16829645`)
- Maximum byte count formats without overflow: `src/output/size_text_tests.rs::size_text_units` (`18446744073709551615`)

## split_exceptions
- No exceptions leave both lists empty: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order` (`empty`)
- Undated stays in force: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order` (`undated`)
- Expiry today still holds: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order`
- Future expiry stays active: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order`
- Earlier dates expire with dates attached: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order`
- Both lists preserve file order: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order`

## state_json
- No home gives null entries, recording false and bounds: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`no home folder`)
- Missing entries retain paths and null fields without not_read: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`nothing there`)
- Unreadable entries include not_read and null fields: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`state folder refused`)
- Recording off: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`nothing there`)
- Ignored config carries reason: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`nothing there`)
- Recording on and state path: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Missing configuration indicates defaults: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Savings log includes older size: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Log last time retained: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Telemetry totals include older bytes: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Telemetry file order and stems or paths preserved: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Unreadable telemetry file gives reason: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Empty telemetry log has no last entry: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Session totals include oldest UTC date: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Install record retained: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Import record includes log facts: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Retention bounds present: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Read config is neither missing nor ignored: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- Missing telemetry file retains identity: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- No oldest session date when empty: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- Unreadable older log has no numeric size: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- Empty savings has no last entry: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- Last log includes folder: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Installed bytes have null last and lines: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Absent older size is null: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)

## state_text
- No home prints only absent variable and no-state line: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`no home folder`)
- Missing paths marked none: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`nothing there`)
- Refused paths carry reason: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`state folder refused`)
- Recording off: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`nothing there`)
- Ignored config carries reason: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`nothing there`)
- Recording on and state path: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Missing configuration indicates defaults: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Savings log includes older size: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Log last time retained: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Telemetry totals include older bytes: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Telemetry file order and stems or paths preserved: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Unreadable telemetry file gives reason: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Empty telemetry log has no last entry: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Session totals include oldest UTC date: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Install record retained: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Import record includes log facts: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Retention bounds present: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Read config is neither missing nor ignored: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Missing telemetry file retains identity: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- No oldest session date when empty: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Unreadable older log has no numeric size: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Empty savings has no last entry: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Unreadable older log states reason: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Recording on suggests off: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Last telemetry includes folder: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Missing older log omitted: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Log field descriptions follow sections: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Recording off suggests on: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`nothing there`)

## stats_json
- Epoch and empty repositories with zero totals: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`nothing in the period`)
- UTC start: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`two repositories`)
- Escape folder quotes and backslashes: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`two repositories`)
- Keep repository order and numeric counts: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`two repositories`)
- Ordered total, estimate and method fields: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`two repositories`)

## stats_text
- No repositories still prints zero total and method: `src/output/stats_text_tests.rs::stats_text_prints_each_repository_the_total_and_the_method` (`nothing in the period`)
- Repository lines in order: `src/output/stats_text_tests.rs::stats_text_prints_each_repository_the_total_and_the_method` (`two repositories`)
- Group checks and saved tokens: `src/output/stats_text_tests.rs::stats_text_prints_each_repository_the_total_and_the_method` (`two repositories`)
- Total precedes method and final newline: `src/output/stats_text_tests.rs::stats_text_prints_each_repository_the_total_and_the_method` (`two repositories`)

## stats_totals_of
- nothing: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`nothing`)
- the edge counts, a second before does not: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`the edge counts, a second before does not`)
- blank lines ignored, one folder summed: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`blank lines ignored, one folder summed`)
- output above baseline saves 0: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`output above baseline saves 0`)
- both texts summed, most saved first: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`both texts summed, most saved first`)
- a tie goes by folder: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`a tie goes by folder`)
- folder and overall totals saturate: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`folder and overall totals saturate`)
- Malformed JSON skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Missing fields skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Invalid timestamp skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Non-string folder skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Negative output skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Non-numeric baseline counted as skipped even before period: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)

## StatsWorld::real
- Real log reader finds recorded check under supplied home: `src/app/integration/stats_tests.rs::check_without_line_is_counted_by_stats`
- Current time comes from the passed clock: `src/app/integration/stats_tests.rs::check_without_line_is_counted_by_stats`
- Home is the passed value: `src/app/integration/stats_tests.rs::check_without_line_is_counted_by_stats`

## telemetry_bytes
- Empty totals zero: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`no files`)
- Missing older adds nothing: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`one file, no older`)
- Add readable older size: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`a file and its older`)
- Unreadable older contributes zero: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`an older not read adds 0`)
- Missing file contributes zero: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`files not read add 0`)
- Unreadable file contributes zero: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`files not read add 0`)

## thousands
- Zero unchanged: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`0`)
- Last ungrouped value: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`999`)
- First separator: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`1000`)
- Repeat every three digits from right: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`1234567`)
- Maximum integer retains all digits: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`18446744073709551615`)

## tokens_saved_line
- Render estimate with distinct savings, percent, output, run and baseline values: `src/output/tokens_saved_line_tests.rs::savings_contract_renders_the_complete_line_without_an_ask`
- Group token totals and runs at thousands: `src/output/tokens_saved_line_tests.rs::savings_contract_groups_numbers_at_thousands_boundaries`
- Do not group percentage: `src/output/tokens_saved_line_tests.rs::savings_contract_groups_numbers_at_thousands_boundaries`
- No trailing newline: `src/output/tokens_saved_line_tests.rs::savings_contract_groups_numbers_at_thousands_boundaries`

## unrecorded_next
- No record and nothing placed gives retry: `src/app/unrecorded_next_tests.rs::no_earlier_record_and_nothing_placed_says_nothing_was_placed`
- First placement separates files from folders: `src/app/unrecorded_next_tests.rs::no_earlier_record_separates_files_from_folders`
- Remove folders in reverse order only if empty: `src/app/unrecorded_next_tests.rs::added_folders_are_listed_in_reverse_order_and_only_if_empty`
- Only added folders listed once in reverse order: `src/app/unrecorded_next_tests.rs::earlier_record_with_only_new_folders_lists_each_once_in_reverse_order`
- No additions remain covered: `src/app/unrecorded_next_tests.rs::an_earlier_record_with_nothing_added_still_covers_the_run`
- Only additions need manual cleanup: `src/app/unrecorded_next_tests.rs::an_earlier_record_lists_only_what_this_run_added`
- Duplicate additions and repeated old entries suppressed: `src/app/unrecorded_next_tests.rs::a_duplicate_added_entry_is_listed_once_and_an_earlier_one_pushed_again_not_at_all`
- Files retain placement order: `src/app/unrecorded_next_tests.rs::placed_order_is_kept`

## version_after_name
- Append parenthesized commit: `src/output/version_after_name_tests.rs::the_version_then_the_commit_in_brackets` (`0.1.0, abc1234`)
- Retain unknown commit placeholder: `src/output/version_after_name_tests.rs::the_version_then_the_commit_in_brackets` (`1.2.3, unknown`)

## version_at
- An engine with no version probe returns None on a resolved folder: `src/app/integration/version_at_tests.rs::version_at_rows` (`Tessera on an existing folder`)
- Missing folder returns None: `src/app/integration/version_at_tests.rs::version_at_rows` (`engine on a missing folder`)
- A resolved folder with a readable newer engine version gives Some, so `cctao rules` warns once for it: `tests/world/newer_engine_real.rs::rules_warns_once_for_newer_ruff_named_by_two_rules`

## version_text
- Prefix version and parenthesized commit with cctao: `src/output/version_text_tests.rs::names_cctao_before_the_version_and_the_commit`

## who_of
- Picked commit gives exact id and author without reason: `src/app/who_of_tests.rs::who_of_names_the_picked_commit_or_says_why_not` (`Made(0)`)
- Nonzero index selects corresponding step: `src/app/who_of_tests.rs::who_of_names_the_picked_commit_or_says_why_not` (`Made(1)`)
- Merge gives reason without author: `src/app/who_of_tests.rs::who_of_names_the_picked_commit_or_says_why_not` (`InMerge`)
- Uncommitted change gives reason without author: `src/app/who_of_tests.rs::who_of_names_the_picked_commit_or_says_why_not` (`NotCommitted`)

## write_case_files
- each file inside the folder, in order: `src/app/write_case_files_tests.rs::write_case_files_rows` (`each file inside the folder, in order`)
- a name above the folder is refused, nothing written for it or after it: `src/app/write_case_files_tests.rs::write_case_files_rows` (`a name above the folder is refused, nothing written for it or after it`)
- an absolute name is refused: `src/app/write_case_files_tests.rs::write_case_files_rows` (`an absolute name is refused`)
- a failed write stops the rest: `src/app/write_case_files_tests.rs::write_case_files_rows` (`a failed write stops the rest`)

## write_check_json
- Object receives saved member without counting it in output: `src/app/integration/run_check_savings_tests.rs::json_has_exact_saved_object_and_one_report_without_the_text_line`
- Output counts Unicode characters rather than bytes: `src/app/integration/run_check_savings_tests.rs::json_counts_unicode_report_characters_not_bytes`
- Null remains unchanged with savings returned: `src/app/write_check_json_tests.rs::non_object_keeps_its_shape` (`null`)
- Array remains unchanged with savings returned: `src/app/write_check_json_tests.rs::non_object_keeps_its_shape` (`array`)

## write_check_text
- Enabled with one run prints line before unchanged body: `src/app/integration/run_check_savings_tests.rs::text_line_rounds_half_up_and_precedes_the_unchanged_body`
- Zero-length engine output still counts as run: `src/app/integration/run_check_savings_tests.rs::zero_baseline_still_prints_line_for_an_empty_run`
- No run suppresses line even when enabled: `src/app/integration/run_check_savings_tests.rs::only_some_counts_as_a_run_and_none_alone_has_no_line`
- Disabled line keeps body and returned savings: `src/app/integration/run_check_home_tests.rs::disabled_line_leaves_text_json_and_logging_available`
- Body measured in Unicode characters: `src/app/integration/run_check_savings_tests.rs::text_counts_unicode_report_characters_not_bytes`
- Output over baseline floors savings at zero: `src/app/integration/run_check_savings_tests.rs::savings_floor_at_zero_when_output_exceeds_baseline`

## write_failure
- Text error only on stderr, exit two: `src/app/write_failure_tests.rs::text_writes_the_error_on_stderr_only_and_returns_2`
- JSON additionally writes error, exit and remedy on stdout: `src/app/write_failure_tests.rs::json_also_writes_the_one_line_object_on_stdout`

## write_import
- Valid edit installs config, records and moves settings: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`ruff.toml`)
- Cut import writes backup and remainder: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`pyproject.toml`)
- Invalid edit restores original and returns problems: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`invalid edit`)
- Occupied generated path restores rules without deleting existing config: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`occupied config`)
- Record failure restores rules and removes newly created config: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`blocked record`)
- Move failure restores rules, removes config and closes record: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`missing settings`)
- Mode lookup fails before rule write: `src/app/integration/write_import_tests.rs::conditions_initial_rule_errors` (`missing`)
- Initial rule replacement fails: `src/app/integration/write_import_tests.rs::conditions_initial_rule_errors` (`directory`)
- Invalid edit rollback fails and names rule file: `src/app/write_import_tests.rs::write_import_rows` (`rollback fails`)
- Rollback error appended when original cannot be rewritten: `src/app/write_import_tests.rs::write_import_rows` (`put back fails after config write fails`)
- Rollback error appended when generated config cannot be removed: `src/app/integration/write_import_tests.rs::blocked_record_reports_config_removal_failure`
- Failed move followed by failed close names record: `src/app/integration/write_import_tests.rs::failed_move_and_close_names_record`

## write_new
- Fresh backup contains complete cut text: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`pyproject.toml`)
- Existing path causes named error without truncation: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`occupied config`)
- Partial write failure leaves no file and names path: `src/app/write_new_tests.rs::write_new_rows` (`short write`)

## write_newer_warnings
- Duplicate engine warns once: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`duplicate`)
- Tested version silent: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`tested`)
- Newer version warns: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`newer`)
- Older version warns: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`older`)
- Unreadable version warns: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`unreadable`)
- No probe stays silent: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`no probe`)
- Warnings retain first occurrence order: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`first seen order`)

## write_problems
- Text prints each problem and next step with exit two: `src/app/write_problems_tests.rs::text_is_each_problem_line_then_the_next_line`
- Single JSON object includes problems, exit and next: `src/app/write_problems_tests.rs::json_is_the_problems_object_with_exit_and_next_on_one_line`

## write_usage_error
- Prefixed error then next step on separate terminated lines: `src/app/write_usage_error_tests.rs::writes_what_then_next_each_on_its_own_line`
