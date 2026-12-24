// codechi:test zut
//! ZUT for syntax_problem.rs.

use super::syntax_problem::syntax_problem;
use crate::Problem;
use toml::de::DeTable;

#[test]
fn a_toml_error_with_no_span_is_a_problem_at_1_1() {
    let error = <toml::de::Error as serde::de::Error>::custom("boom");
    let expected = Problem {
        line: 1,
        col: 1,
        what: "TOML syntax error: boom".to_string(),
        fix: "Correct the TOML syntax at this position.".to_string(),
    };
    assert_eq!(syntax_problem("", &error), expected);
}

#[test]
fn a_syntax_error_is_a_problem_at_its_span_with_the_toml_message() {
    // The second `=` of line 2 is the first byte toml cannot read: line 2, column 6.
    let text = "version = 1\nid = = 3\n";
    let e = DeTable::parse(text).expect_err("two `=` in a row");
    let problem = syntax_problem(text, &e);
    assert_eq!((problem.line, problem.col), (2, 6), "{problem:?}");
    assert_eq!(problem.what, format!("TOML syntax error: {}", e.message().trim()));
    assert!(problem.what.len() > "TOML syntax error: ".len(), "toml's message is kept: {problem:?}");
    assert_eq!(problem.fix, "Correct the TOML syntax at this position.");
}
