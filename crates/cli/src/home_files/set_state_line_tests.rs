// codechi:test zut

use super::set_state_line;

const NOT_ONE_LINE: &str = "state is not a one-line key cctao can set";

#[test]
fn set_state_line_sets_only_the_state_value() {
    let cases: [(&str, &str, bool, Result<&str, &str>); 17] = [
        ("empty", "", false, Ok("state = false\n")),
        ("insert above other keys", "# c\nsavings_line = false\n", true, Ok("state = true\n# c\nsavings_line = false\n")),
        ("insert keeps CRLF", "savings_line = true\r\n", false, Ok("state = false\r\nsavings_line = true\r\n")),
        ("insert above a table", "[later]\nvalue = 2\n", false, Ok("state = false\n[later]\nvalue = 2\n")),
        ("state inside table", "[t]\nstate = 1\n", true, Ok("state = true\n[t]\nstate = 1\n")),
        ("stateful is another key", "stateful = 1\n", true, Ok("state = true\nstateful = 1\n")),
        ("replace bare", "state = true\n", false, Ok("state = false\n")),
        ("same value kept", "state = true\n", true, Ok("state = true\n")),
        ("indent, blanks and comment kept", "  state\t=  true   # keep\n", false, Ok("  state\t=  false   # keep\n")),
        ("no blanks", "state=false", true, Ok("state=true")),
        ("double-quoted key", "\"state\" = true\n", false, Ok("\"state\" = false\n")),
        ("single-quoted key", "'state' = true # x\r\n", false, Ok("'state' = false # x\r\n")),
        ("first state line only, CRLF kept", "a = 1\r\nstate = true\r\nb = 2\r\n", false, Ok("a = 1\r\nstate = false\r\nb = 2\r\n")),
        ("string value with a hash", "state = \"a#b\" # c\n", false, Ok("state = false # c\n")),
        ("state table", "[state]\nx = 1\n", true, Err(NOT_ONE_LINE)),
        ("dotted key", "state.x = 1\n", true, Err(NOT_ONE_LINE)),
        ("multi-line value", "state = [\n  1,\n]\n", false, Err(NOT_ONE_LINE)),
    ];
    for (name, text, on, expected) in cases {
        assert_eq!(set_state_line(text, on), expected.map(str::to_string).map_err(str::to_string), "{name}");
    }
    let why = set_state_line("state = [not toml\n", false).unwrap_err();
    assert!(!why.is_empty() && !why.contains('\n') && why != NOT_ONE_LINE, "not TOML: {why:?}");
}
