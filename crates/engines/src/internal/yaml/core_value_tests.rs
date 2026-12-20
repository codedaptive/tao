// codechi:test zut
use super::core_value;
use saphyr_parser::ScalarStyle;

#[test]
fn plain_core_values() {
    for (text, want) in [
        ("", "null"), ("~", "null"), ("null", "null"), ("Null", "null"), ("NULL", "null"),
        ("nUll", "string nUll"), ("true", "bool true"), ("True", "bool true"), ("TRUE", "bool true"),
        ("false", "bool false"), ("False", "bool false"), ("FALSE", "bool false"), ("fAlse", "string fAlse"),
        ("+012", "number 12"), ("-12", "number -12"), ("-0.0", "number 0"),
        ("0o17", "number 15"), ("0xAf", "number 175"), ("0o", "string 0o"), ("0x", "string 0x"),
        ("0o8", "string 0o8"), ("0xG", "string 0xG"), ("-0x1", "string -0x1"),
        ("9007199254740993", "number 9007199254740992"), ("1e400", "number inf"), ("1e-400", "number 0"),
        ("-.5", "number -0.5"), ("1.", "number 1"), ("1.25E+2", "number 125"), ("2e-1", "number 0.2"),
        (".inf", "number inf"), ("+.Inf", "number inf"), ("-.INF", "number -inf"),
        (".nan", "number NaN"), (".NaN", "number NaN"), (".NAN", "number NaN"),
        ("+.nan", "string +.nan"), ("inf", "string inf"), ("nan", "string nan"), (".", "string ."),
        ("+", "string +"), ("1e", "string 1e"), ("1e-", "string 1e-"), ("1.2.3", "string 1.2.3"),
        ("1_0", "string 1_0"), ("１", "string １"), ("word", "string word"),
    ] {
        assert_eq!(core_value(text, ScalarStyle::Plain, None).as_deref(), Ok(want), "{text:?}");
    }
}
