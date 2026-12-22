// codechi:test rit
//! Unit tests for loosened_text.rs: the exact lines for literal entries of thirteen loosening kinds, all but a dropped expiry
//! (see `every_kind`), each ending in who made it or why no commit is named.
//! RuleNotApplicable also comes from a real rule file and is covered by the cross-crate integration test `rules_loosened_rule_not_applicable`.
//! SetOlder is covered only by ZUTs (these, and rules' own set_loosenings_tests.rs), because only version 1 of each
//! set exists.

use super::loosened_text;
use super::loosening_entry::LooseningEntry;
use super::who::Who;
use rules::{Loosening, LooseningKind as K};
use std::path::Path;

const ANA: &str = "0123456789abcdef0123456789abcdef01234567";
const BEN: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// Who an entry names: a commit and its author, or the why when there is none.
enum Said {
    By(&'static str, &'static str),
    Why(&'static str),
}

fn l(kind: K, about: &str, before: Option<&str>, after: Option<&str>, said: Said, approval: Option<&str>) -> LooseningEntry {
    let (who, why) = match said {
        Said::By(commit, author) => (Some(Who { commit: commit.to_string(), author: author.to_string() }), None),
        Said::Why(why) => (None, Some(why.to_string())),
    };
    LooseningEntry {
        loosening: Loosening {
            kind,
            about: about.to_string(),
            before: before.map(str::to_string),
            after: after.map(str::to_string),
        },
        who,
        why,
        approval: approval.map(str::to_string),
    }
}

/// One entry of each kind but a dropped expiry, with before and after as each kind has them, and who made it, why
/// not, and an approval where an exception carries one; loosened_json_tests.rs reads it too. A dropped expiry is left
/// out: only an exception with no expires date can give one.
pub(super) fn every_kind() -> Vec<LooseningEntry> {
    use Said::{By, Why};
    const NC: &str = "not committed";
    vec![
        l(K::RuleGone, "r1", None, None, By(ANA, "Ana <ana@example.com>"), None),
        l(K::RuleNotApplicable, "r2", None, Some("needs param max"), Why(NC), None),
        l(K::SeverityLowered, "r3", Some("error"), Some("warning"), Why(NC), None),
        l(K::PathRemoved, "r4", Some("src/**"), None, Why(NC), None),
        l(K::PathsLimited, "r5", None, Some("a/**, b/**"), Why(NC), None),
        l(K::ExcludeAdded, "r6", None, Some("gen/**"), Why(NC), None),
        l(K::KitRemoved, "r7", Some("core"), None, Why(NC), None),
        l(K::KitsLimited, "r8", None, Some("core, cli"), Why(NC), None),
        l(K::OutsideKitAdded, "r9", None, Some("vendor"), Why(NC), None),
        l(K::ExceptionAdded, "r10", None, Some("old.rs (E1)"), By(BEN, "Ben <ben@example.com>"), Some("verified")),
        l(K::ExpiryLater, "r11", Some("2026-01-01"), Some("2027-01-01"), Why(NC), Some("not verified: not committed")),
        l(K::SetDropped, "standard", Some("1"), None, Why(NC), None),
        l(K::SetOlder, "house", Some("2"), Some("1"), Why("made across several commits or in a merge"), None),
    ]
}

#[test]
fn every_kind_one_line_each_in_order() {
    let text = loosened_text(Path::new("/repo/tao.toml"), "main", &every_kind());
    assert_eq!(
        text,
        "rule file: /repo/tao.toml\n\
         base: main\n\
         loosened (13):\n  \
         rule_gone  r1  by Ana <ana@example.com> (0123456789ab)\n  \
         rule_not_applicable  r2  after: needs param max  (not committed)\n  \
         severity_lowered  r3  before: error  after: warning  (not committed)\n  \
         path_removed  r4  before: src/**  (not committed)\n  \
         paths_limited  r5  after: a/**, b/**  (not committed)\n  \
         exclude_added  r6  after: gen/**  (not committed)\n  \
         kit_removed  r7  before: core  (not committed)\n  \
         kits_limited  r8  after: core, cli  (not committed)\n  \
         outside_kit_added  r9  after: vendor  (not committed)\n  \
         exception_added  r10  after: old.rs (E1)  by Ben <ben@example.com> (fedcba987654)\n  \
         expiry_later  r11  before: 2026-01-01  after: 2027-01-01  (not committed)\n  \
         set_dropped  standard  before: 1  (not committed)\n  \
         set_older  house  before: 2  after: 1  (made across several commits or in a merge)\n"
    );
}
