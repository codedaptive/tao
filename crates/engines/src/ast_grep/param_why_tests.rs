// codechi:test zut
use super::param_why;
use crate::ParamError;

#[test]
fn formats_rule_param_errors() {
    for (err, expected) in [
        (ParamError::Unknown { name: "names".into() }, "unknown param {{names}} in r.yml"),
        (
            ParamError::Bad { name: "names".into(), why: "not a string".into() },
            "param names in r.yml: not a string",
        ),
    ] {
        assert_eq!(param_why(err, "r.yml"), expected);
    }
}
