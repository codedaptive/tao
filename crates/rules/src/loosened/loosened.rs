//! `loosened`: what a change to a rule file loosened.

use super::Loosening;
use super::approvals_loosenings::approvals_loosenings;
use super::exception_loosenings::exception_loosenings;
use super::kit_loosenings::kit_loosenings;
use super::rule_loosenings::rule_loosenings;
use super::set_loosenings::set_loosenings;
use super::settings_win_loosening::settings_win_loosening;
use crate::RuleFile;

/// The ways `now` is looser than `base` that this compares. It compares two `RuleFile`s with their taken sets resolved; it reads no
/// file and runs nothing.
///
/// For each rule in force at the base (`not_applicable` None), matched by id:
/// - RuleGone: now has it in neither `rules` nor `not_applicable_rules`. A rule an `[[override]]` turns off is left
///   out of the `RuleFile` entirely, so off and gone are one kind; so is a rule a newer set retired.
/// - RuleNotApplicable: now has it in `not_applicable_rules`, with its reason.
/// - SeverityLowered: now's severity is lower (error or warning to watch, or error to warning).
/// - Paths narrowed: `paths` empty covers every file. Paths are narrowed when a pattern written in the base's `paths`
///   is missing from now's non-empty `paths` (PathRemoved, one per pattern), or when the base's `paths` is empty and
///   now's is not (PathsLimited). Excludes are widened when a pattern written in now's `exclude` is missing from the
///   base's (ExcludeAdded, one per pattern). Patterns are compared as written, so a rewritten pattern is one removed
///   and one added.
/// - Kits narrowed: `kits` empty sets no kit limit. Kits are narrowed when a kit written in the base's `kits` is
///   missing from now's non-empty `kits` (KitRemoved, one per kit), or when the base's `kits` is empty and now's is
///   not (KitsLimited). Outside kits are widened when a kit written in now's `outside_kits` is missing from the base's
///   (OutsideKitAdded, one per kit).
/// - Params, key by key in name order: ThresholdRaised when a threshold (`max_complexity`, `max_lines`,
///   `max_nesting`, `max_ratio`, `floor`) is a higher number; AllowAdded per lint new in a clippy rule's `allow`;
///   ParamsChanged for any other difference in a key.
/// - CheckChanged, EngineChanged, ConfigChanged when `check`, `engine` or `config` differs; KindToSecurity when
///   `kind` moved from quality to security; OnlyWithBaseAdded when `only_with_base` moved from false to true.
///
/// Rules not applicable at the base, and rules only now has, give nothing. Then for exceptions, at most one each: a
/// base exception covers one now when it has the same rule and path and its `what` is None or the same, so dropping a
/// `what` widens and adding one narrows. ExceptionAdded: an exception now that no base exception covers. For a covered
/// one, the base's date is the latest `expires` of its covering exceptions when all have one: ExpiryLater when now's
/// `expires` is later. An exception whose approver alone is new gives nothing: it loosens nothing (SPEC-baseline,
/// Still not listed). Then for baseline sets
/// ("name@version"): SetDropped when now takes no set of the name; SetOlder when now's version is lower, both read
/// as u32. A dropped set's rules are still reported RuleGone. Then KitChanged for each base kit now also defines
/// whose `paths` differ as patterns written, order aside. Then ApprovalsWeakened when the base's `[approvals]` is
/// gone or its `by` moved from signature to author. Then SettingsWinChanged when `settings_win` differs, either way
/// (absent reads as project).
///
/// The order: the rule loosenings, in the base's `rules_in_order` and per rule in the order above (severity, removed
/// paths in the base's order, limited paths, added excludes in now's order, removed kits in the base's order, limited
/// kits, added outside kits in now's order, params, check, engine, config, kind, only_with_base); then the
/// exceptions in now's file order; then the baseline entries in the base's order; then the kits in the base's order;
/// then approvals; then settings_win. Tightenings give nothing, except that a `settings_win` change is listed either
/// way. Not compared: a rule's `fix`, the `owner` of the file or a kit, and an exception's `reason` or `approved`
/// alone. CheckFileChanged and ConfigFileChanged, a change in the bytes of a file a rule names, are cli's to find.
pub fn loosened(base: &RuleFile, now: &RuleFile) -> Vec<Loosening> {
    let mut found = rule_loosenings(base, now);
    found.extend(exception_loosenings(base, now).into_iter().map(|(_, loosening)| loosening));
    found.extend(set_loosenings(base, now));
    found.extend(kit_loosenings(base, now));
    found.extend(approvals_loosenings(base, now));
    found.extend(settings_win_loosening(base, now));
    found
}
