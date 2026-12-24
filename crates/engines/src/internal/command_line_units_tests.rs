// codechi:test zut
use super::command_line_units;
use std::ffi::{OsStr, OsString};

#[test]
fn command_line_counts_quoted_program_and_each_argument() {
    for (name, program, args, expected) in [
        ("no arguments", "rg", vec![], 4),
        ("worked example", "rg", vec!["-e", "a b"], 13),
        ("program with space", "my tool", vec!["a", ""], 14),
        ("program always quoted", "x", vec!["a", "b"], 7),
    ] {
        let args: Vec<OsString> = args.into_iter().map(OsString::from).collect();
        assert_eq!(command_line_units(OsStr::new(program), &args), expected, "{name}");
    }
}
