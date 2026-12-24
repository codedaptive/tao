// codechi:test zut
use super::{clippy_records, Rejection};

#[test]
fn clippy_records_validates_the_whole_output() {
    let finished = r#"{"reason":"build-finished","success":true}"#;
    let refused = r#"{"reason":"compiler-message","message":{"message":"unknown lint `a_b`","code":{"code":"E0602"},"spans":[]}}"#;
    let failed = "{\"reason\":\"build-finished\",\"success\":false}\n";
    for (stdout, expected) in [
        (r#"{"reason":"build-finished"}"#.into(), Err(Rejection::Output("the build failed"))),
        (format!("{finished}\n{failed}"), Err(Rejection::Output("the build failed"))),
        (format!("{failed}{finished}"), Ok(vec![failed, finished])),
        (
            format!("{{\"reason\":\"artifact\"}}\r\n \t\n{finished}"),
            Ok(vec!["{\"reason\":\"artifact\"}\r\n", finished]),
        ),
        (format!("{finished}\nbad"), Err(Rejection::Output("output is not JSON lines"))),
        (
            format!("{refused}\nbad"),
            Err(Rejection::Check("clippy did not take check `a-b` whole: unknown lint `a_b`".into())),
        ),
        (r#"{"reason":"build-finished","success":false}"#.into(), Err(Rejection::Output("the build failed"))),
        (String::new(), Err(Rejection::Output("no build-finished record"))),
    ] {
        let actual = clippy_records(&stdout, &["x", "a-b"])
            .map(|records| records.into_iter().map(|(line, _)| line).collect::<Vec<_>>());
        assert_eq!(actual, expected, "{stdout:?}");
    }
}
