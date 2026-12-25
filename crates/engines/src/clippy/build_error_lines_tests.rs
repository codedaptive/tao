// codechi:test zut
use super::{build_error_lines, read_record, Record};
use serde_json::json;

type Place<'a> = Option<(&'a str, u32, u32)>;

fn printed(id: &str, kind: &str, level: &str, code: Option<&str>, place: Place, message: &str) -> String {
    let spans: Vec<_> = place
        .iter()
        .map(|(file, line, col)| json!({"file_name": file, "line_start": line, "column_start": col, "is_primary": true}))
        .collect();
    json!({
        "reason": "compiler-message",
        "package_id": id,
        "target": {"kind": [kind]},
        "message": {"message": message, "level": level, "code": code.map(|code| json!({"code": code})), "spans": spans},
    })
    .to_string()
}

fn numbered(member: &str, count: u32) -> Vec<String> {
    let id = format!("path+file:///w/{member}#0.1.0");
    (1..=count).map(|n| printed(&id, "lib", "error", None, Some(("src/lib.rs", n, 1)), "bad")).collect()
}

fn twenty_members() -> Vec<String> {
    let k01 = "path+file:///w/libs/one#k01@0.1.0";
    let k02 = "path+file:///w/k02#0.1.0";
    let k04 = "path+file:///w/libs/four#k04@0.1.0";
    let k05 = "path+file:///w/k05#0.1.0";
    let k12 = "path+file:///w/k12#0.1.0";
    let k16 = "path+file:///w/libs/sixteen#k16@0.1.0";
    let k20 = "path+file:///w/libs/twenty#k20@0.1.0";
    vec![
        printed(k02, "lib", "error", Some("E0425"), Some(("k02/src/lib.rs", 3, 5)), "cannot find value `two`"),
        printed(k02, "lib", "error", Some("E0308"), Some(("k02/src/lib.rs", 9, 1)), "mismatched types"),
        printed(k01, "lib", "warning", Some("unused_variables"), Some(("libs/one/src/lib.rs", 1, 1)), "unused `one`"),
        printed(k01, "lib", "error", Some("E0463"), None, "can't find crate for `one`"),
        printed(k01, "lib", "error", Some("E0308"), Some(("libs/one/src/lib.rs", 8, 2)), "mismatched types"),
        printed(
            "path+file:///w/k03#0.1.0",
            "bin",
            "error",
            None,
            Some(("k03/src/main.rs", 4, 1)),
            "expected item, found `}`",
        ),
        printed(k04, "lib", "error", Some("E0382"), Some(("libs/four/src/lib.rs", 8, 20)), "use of moved value"),
        printed(k04, "test", "error", Some("E0382"), Some(("libs/four/src/lib.rs", 8, 20)), "use of moved value"),
        printed(k05, "lib", "failure-note", None, None, "Some errors have detailed explanations: E0061."),
        printed(k05, "lib", "error", Some("E0061"), Some(("k05/src/lib.rs", 2, 3)), "takes 1 argument"),
        printed(k05, "lib", "error", Some("E0061"), Some(("k05/src/lib.rs", 5, 3)), "takes 1 argument"),
        printed(k05, "lib", "error", Some("E0061"), Some(("k05/src/lib.rs", 7, 3)), "takes 1 argument"),
        printed(
            "path+file:///w/k06#0.1.0",
            "lib",
            "error: internal compiler error",
            None,
            Some(("k06/src/lib.rs", 1, 1)),
            "unexpected panic",
        ),
        printed(
            "path+file:///w/k07#0.1.0",
            "lib",
            "error",
            Some("E0277"),
            Some(("k07/src/lib.rs", 5, 10)),
            "`Seven: Clone` is not satisfied\n`Clone` is not implemented for `Seven`",
        ),
        printed("path+file:///w/k08#0.1.0", "bin", "error", None, None, "linking with `cc` failed"),
        printed("path+file:///w/k10#0.1.0", "lib", "error", Some("E0505"), Some(("k10/src/lib.rs", 10, 1)), "ten"),
        printed("path+file:///w/k09#0.1.0", "lib", "error", Some("E0502"), Some(("k09/src/lib.rs", 9, 1)), "nine"),
        printed(k20, "lib", "error", Some("E0004"), Some(("libs/twenty/src/lib.rs", 20, 1)), "twenty"),
        printed(k20, "lib", "error", Some("E0308"), Some(("libs/twenty/src/lib.rs", 21, 1)), "mismatched types"),
        printed("path+file:///w/k11#0.1.0", "lib", "error", Some("E0106"), Some(("k11/src/lib.rs", 11, 1)), "eleven"),
        printed(k12, "lib", "error", Some("E0423"), Some(("k12/src/lib.rs", 12, 1)), "twelve"),
        printed("path+file:///w/k13#0.1.0", "lib", "error", Some("E0603"), Some(("k13/src/lib.rs", 13, 1)), "thirteen"),
        printed(k12, "lib", "error", Some("E0308"), Some(("k12/src/lib.rs", 22, 1)), "mismatched types"),
        printed("path+file:///w/k14#0.1.0", "lib", "error", Some("E0616"), Some(("k14/src/lib.rs", 14, 1)), "fourteen"),
        printed("path+file:///w/k15#0.1.0", "lib", "error", Some("E0404"), Some(("k15/src/lib.rs", 15, 1)), "fifteen"),
        printed(k16, "lib", "error", Some("E0046"), Some(("libs/sixteen/src/lib.rs", 16, 1)), "sixteen"),
        printed(k16, "lib", "error", Some("E0308"), Some(("libs/sixteen/src/lib.rs", 26, 1)), "mismatched types"),
        printed(k16, "lib", "error", Some("E0308"), Some(("libs/sixteen/src/lib.rs", 36, 1)), "mismatched types"),
        printed("path+file:///w/k17#0.1.0", "lib", "error", Some("E0053"), Some(("k17/src/lib.rs", 17, 1)), "seventeen"),
        printed("path+file:///w/k18#0.1.0", "lib", "error", Some("E0117"), Some(("k18/src/lib.rs", 18, 1)), "eighteen"),
        printed("path+file:///w/k19#0.1.0", "test", "error", Some("E0425"), Some(("k19/tests/it.rs", 19, 1)), "nineteen"),
    ]
}

#[test]
fn build_error_lines_names_every_failed_member() {
    let fixture = include_str!("fixtures/clippy_20_members.jsonl");
    let unused = printed(
        "path+file:///w/a#0.1.0",
        "lib",
        "warning",
        Some("unused_variables"),
        Some(("src/lib.rs", 1, 1)),
        "unused `a`",
    );
    for (row, stdout, expected) in [
        (
            "cli receipt fixture",
            fixture.lines().map(String::from).collect(),
            &[
                "m01: m01/src/lib.rs:3:5: error[E0425]: cannot find value `one` in this scope",
                "m03: m03/src/lib.rs:1:5: error[E0432]: unresolved import `crate::three`",
                "m02: m02/src/main.rs:6:13: error[E0433]: failed to resolve: use of undeclared type `Two`",
                "m04: m04/src/lib.rs:7:17: error[E0412]: cannot find type `Four` in this scope",
                "m05: m05/src/lib.rs:12:11: error[E0599]: no method named `five` found for struct `Kit` in the current scope",
                "m06: m06/src/lib.rs:5:10: error[E0277]: the trait bound `Six: Clone` is not satisfied",
                "m07: m07/src/lib.rs:8:20: error[E0382]: borrow of moved value: `seven`",
                "m08: m08/src/lib.rs:14:9: error[E0499]: cannot borrow `eight` as mutable more than once at a time",
                "m09: m09/src/lib.rs:10:22: error[E0502]: cannot borrow `nine` as immutable because it is also borrowed as mutable",
                "m10: m10/src/lib.rs:17:10: error[E0505]: cannot move out of `ten` because it is borrowed",
                "m11: libs/11/src/lib.rs:2:12: error[E0106]: missing lifetime specifier",
                "m12: libs/12/src/lib.rs:5:9: error[E0423]: expected value, found struct `Twelve`",
                "m13: libs/13/src/lib.rs:3:16: error[E0603]: function `thirteen` is private",
                "m14: libs/14/src/lib.rs:11:7: error[E0616]: field `fourteen` of struct `Kit` is private",
                "m15: libs/15/src/lib.rs:4:6: error[E0404]: expected trait, found struct `Fifteen`",
                "m16: libs/16/src/lib.rs:9:1: error[E0046]: not all trait items implemented, missing: `sixteen`",
                "m17: libs/17/src/lib.rs:13:20: error[E0053]: method `seventeen` has an incompatible type for trait",
                "m18: libs/18/src/lib.rs:6:1: error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate",
                "m19: libs/19/tests/nineteen.rs:2:5: error[E0425]: cannot find function `nineteen` in this scope",
                "m20: libs/20/src/lib.rs:15:11: error[E0004]: non-exhaustive patterns: `Twenty::Other` not covered",
                "+6 more",
            ][..],
        ),
        (
            "20 hand-made members",
            twenty_members(),
            &[
                "k02: k02/src/lib.rs:3:5: error[E0425]: cannot find value `two`",
                "k01: error[E0463]: can't find crate for `one`",
                "k03: k03/src/main.rs:4:1: error: expected item, found `}`",
                "k04: libs/four/src/lib.rs:8:20: error[E0382]: use of moved value",
                "k05: k05/src/lib.rs:2:3: error[E0061]: takes 1 argument",
                "k06: k06/src/lib.rs:1:1: error: unexpected panic",
                "k07: k07/src/lib.rs:5:10: error[E0277]: `Seven: Clone` is not satisfied",
                "k08: error: linking with `cc` failed",
                "k10: k10/src/lib.rs:10:1: error[E0505]: ten",
                "k09: k09/src/lib.rs:9:1: error[E0502]: nine",
                "k20: libs/twenty/src/lib.rs:20:1: error[E0004]: twenty",
                "k11: k11/src/lib.rs:11:1: error[E0106]: eleven",
                "k12: k12/src/lib.rs:12:1: error[E0423]: twelve",
                "k13: k13/src/lib.rs:13:1: error[E0603]: thirteen",
                "k14: k14/src/lib.rs:14:1: error[E0616]: fourteen",
                "k15: k15/src/lib.rs:15:1: error[E0404]: fifteen",
                "k16: libs/sixteen/src/lib.rs:16:1: error[E0046]: sixteen",
                "k17: k17/src/lib.rs:17:1: error[E0053]: seventeen",
                "k18: k18/src/lib.rs:18:1: error[E0117]: eighteen",
                "k19: k19/tests/it.rs:19:1: error[E0425]: nineteen",
                "+8 more",
            ],
        ),
        (
            "fill order",
            [numbered("A", 8), numbered("B", 2), numbered("C", 10)].concat(),
            &[
                "A: src/lib.rs:1:1: error: bad",
                "B: src/lib.rs:1:1: error: bad",
                "C: src/lib.rs:1:1: error: bad",
                "A: src/lib.rs:2:1: error: bad",
                "B: src/lib.rs:2:1: error: bad",
                "C: src/lib.rs:2:1: error: bad",
                "A: src/lib.rs:3:1: error: bad",
                "C: src/lib.rs:3:1: error: bad",
                "A: src/lib.rs:4:1: error: bad",
                "C: src/lib.rs:4:1: error: bad",
                "A: src/lib.rs:5:1: error: bad",
                "C: src/lib.rs:5:1: error: bad",
                "A: src/lib.rs:6:1: error: bad",
                "C: src/lib.rs:6:1: error: bad",
                "A: src/lib.rs:7:1: error: bad",
                "C: src/lib.rs:7:1: error: bad",
                "A: src/lib.rs:8:1: error: bad",
                "C: src/lib.rs:8:1: error: bad",
                "+2 more",
            ],
        ),
        (
            "under the cap",
            [numbered("B", 2), numbered("A", 2)].concat(),
            &[
                "B: src/lib.rs:1:1: error: bad",
                "A: src/lib.rs:1:1: error: bad",
                "B: src/lib.rs:2:1: error: bad",
                "A: src/lib.rs:2:1: error: bad",
            ],
        ),
        ("no error-level record", vec![unused], &[]),
    ] {
        let records: Vec<Record> = stdout.iter().map(|line| read_record(line).expect(row)).collect();
        assert_eq!(build_error_lines(&records), expected, "{row}");
    }
}
