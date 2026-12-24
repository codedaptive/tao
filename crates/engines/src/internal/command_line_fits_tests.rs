// codechi:test zut
use super::command_line_fits;
use procio::Cmd;

#[test]
fn command_line_limit_includes_the_terminating_nul() {
    for (name, length, fits) in [
        ("3 program units + 1 space + 32762 argument units = 32766, plus NUL", 32_762, true),
        ("3 program units + 1 space + 32763 argument units = 32767, plus NUL", 32_763, false),
    ] {
        let cmd = Cmd { args: vec!["a".repeat(length).into()], ..Cmd::new("x") };
        assert_eq!(command_line_fits(&cmd), fits, "{name}");
    }
}
