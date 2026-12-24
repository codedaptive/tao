// codechi:test zut

use super::SettingValue::{self, Bool, List, Null, Number, Other, Text};
use super::{silences, SilencerWhen};

fn text(written: &str) -> SettingValue {
    Text(written.to_string())
}

fn list(items: &[&str]) -> SettingValue {
    List(items.iter().map(|item| Some(item.to_string())).collect())
}

#[test]
fn silences_refuses_only_a_value_past_the_default() {
    let nested = || List(vec![Some("a".to_string()), None]);
    let on = SilencerWhen::Bool(true);
    let off = SilencerWhen::Bool(false);
    let none = SilencerWhen::Extra(&[]);
    let extra = SilencerWhen::Extra(&["a", "200"]);
    let missing = SilencerWhen::Missing(&["a", "b"]);
    let one = SilencerWhen::Missing(&["true"]);
    let checks = SilencerWhen::Checks(&["all", "-ST1000"]);
    let no_all = SilencerWhen::Checks(&["a"]);
    let values = SilencerWhen::Values(&["medium", "high", "true", "2"]);
    let above = SilencerWhen::Above(0.8);
    let below = SilencerWhen::Below(3.0);
    let limit = SilencerWhen::Limit(60.0);
    let only = SilencerWhen::Only(&["#nosec"]);
    let exact = SilencerWhen::Exact(&["a", "b"]);
    let rows = [
        ("true where true silences", on, Bool(true), true),
        ("false where true silences", on, Bool(false), false),
        ("false where false silences", off, Bool(false), true),
        ("true where false silences", off, Bool(true), false),
        ("text at a boolean", on, text("false"), true),
        ("mapping at a boolean", on, Other, true),
        ("empty text where true silences, read as false", on, text(""), false),
        ("empty text where false silences, read as false", off, text(""), true),
        ("null where true silences, which keeps the default", on, Null, false),
        ("null where false silences, which keeps the default", off, Null, false),
        ("item with an empty default", none, list(&["a"]), true),
        ("empty list with an empty default", none, list(&[]), false),
        ("empty text with an empty default", none, text(""), false),
        ("null with an empty default", none, Null, false),
        ("text with an empty default", none, text("a"), true),
        ("the default list", extra, list(&["a", "200"]), false),
        ("part of the default list", extra, list(&["200"]), false),
        ("an item past the default list", extra, list(&["a", "200", "b"]), true),
        ("a default item as text", extra, text("a"), false),
        ("a default item as a number", extra, Number(200.0), false),
        ("a number past the default list", extra, Number(201.0), true),
        ("a boolean past the default list", extra, Bool(true), true),
        ("nested item at an exclude list", extra, nested(), true),
        ("mapping at an exclude list", extra, Other, true),
        ("the default selection", missing, list(&["b", "a"]), false),
        ("a selection that adds", missing, list(&["a", "b", "c"]), false),
        ("a selection without a default item", missing, list(&["a", "c"]), true),
        ("a selection of one as text", missing, text("a"), true),
        ("an empty selection", missing, list(&[]), false),
        ("an empty selection as text", missing, text(""), false),
        ("a null selection", missing, Null, false),
        ("a selection of one as a boolean", one, Bool(true), false),
        ("nested item at a selection", missing, List(vec![Some("a".to_string()), Some("b".to_string()), None]), true),
        ("mapping at a selection", missing, Other, true),
        ("the default checks", checks, list(&["all", "-ST1000"]), false),
        ("all checks", checks, list(&["all"]), false),
        ("all checks as text", checks, text("all"), false),
        ("all checks and one more", checks, list(&["all", "ST1000"]), false),
        ("checks without all", checks, list(&["SA1000"]), true),
        ("a check taken out", checks, list(&["all", "-SA1019"]), true),
        ("an empty list of checks, which runs none", checks, list(&[]), true),
        ("an empty string of checks, which runs none", checks, text(""), true),
        ("null checks, which keeps the default", checks, Null, false),
        ("a default without all", no_all, list(&["b"]), false),
        ("an empty list at a default without all", no_all, list(&[]), true),
        ("nested item at the checks", checks, List(vec![Some("all".to_string()), None]), true),
        ("mapping at the checks", checks, Other, true),
        ("a silencing value", values, text("high"), true),
        ("a silencing value in another case", values, text("Medium"), true),
        ("another value", values, text("low"), false),
        ("an empty value", values, text(""), false),
        ("a null value", values, Null, false),
        ("a silencing value as a boolean", values, Bool(true), true),
        ("another value as a boolean", values, Bool(false), false),
        ("a silencing value as a number", values, Number(2.0), true),
        ("another value as a number", values, Number(3.0), false),
        ("list at an enum", values, list(&["low"]), true),
        ("mapping at an enum", values, Other, true),
        ("above the level", above, Number(0.9), true),
        ("at the level", above, Number(0.8), false),
        ("below the level", above, Number(0.1), false),
        ("zero at a level", above, Number(0.0), false),
        ("a negative number at a level", above, Number(-1.0), false),
        ("not a number at a level", above, Number(f64::NAN), true),
        ("text at a level", above, text("0.1"), true),
        ("null at a level, which keeps the default", above, Null, false),
        ("null at a floor", below, Null, false),
        ("null at a limit", limit, Null, false),
        ("mapping at a level", above, Other, true),
        ("under the floor", below, Number(2.0), true),
        ("at the floor", below, Number(3.0), false),
        ("over the floor", below, Number(4.0), false),
        ("not a number at a floor", below, Number(f64::NAN), true),
        ("text at a floor", below, text("4"), true),
        ("above the limit", limit, Number(61.0), true),
        ("at the limit", limit, Number(60.0), false),
        ("zero at a limit", limit, Number(0.0), false),
        ("a negative limit, which switches the limit off", limit, Number(-1.0), true),
        ("not a number at a limit", limit, Number(f64::NAN), true),
        ("text at a limit", limit, text("60"), true),
        ("the one accepted text", only, text("#nosec"), false),
        ("another text where one text is accepted", only, text("#ok"), true),
        ("empty text where one text is accepted", only, text(""), true),
        ("a list where one text is accepted", only, list(&["#nosec"]), true),
        ("a number where one text is accepted", only, Number(1.0), true),
        ("null where one text is accepted", only, Null, false),
        ("the default list where only the default is accepted", exact, list(&["b", "a"]), false),
        ("an empty list where only the default is accepted", exact, list(&[]), false),
        ("a part of the default where only the default is accepted", exact, list(&["a"]), true),
        ("an item past the default where only the default is accepted", exact, list(&["a", "b", "c"]), true),
        ("null where only the default is accepted", exact, Null, false),
    ];
    let failed: Vec<&str> =
        rows.iter().filter(|(_, when, value, want)| silences(*when, value) != *want).map(|(case, ..)| *case).collect();
    assert!(failed.is_empty(), "failed rows: {failed:#?}");
}
