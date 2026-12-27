// codechi:test zut
use super::{command_help, USAGE};

#[test]
fn each_command_gets_its_usage_lines() {
    const STATE_NOTE: &str = "The state folder serves one user, running one install or uninstall at a time.";
    let lines: Vec<_> = USAGE.lines().collect();
    let cases: &[(&str, &[usize], &str)] = &[
        ("check", &[1], ""),
        ("rules", &[2, 3], ""),
        ("baseline", &[4], ""),
        ("install", &[5], STATE_NOTE),
        ("uninstall", &[6], STATE_NOTE),
        ("state", &[7, 8], ""),
        ("stats", &[9], ""),
        ("stat", &[], ""),
        ("import", &[10], ""),
        ("help", &[11], ""),
        ("--version", &[12], ""),
        ("frobnicate", &[], ""),
    ];
    for &(word, indices, tail) in cases {
        let mut expected: String = indices.iter().map(|&i| format!("{}\n", lines[i])).collect();
        if !tail.is_empty() {
            expected.push_str(&format!("\n{tail}\n"));
        }
        assert_eq!(command_help(word), expected, "{word}");
    }
}
