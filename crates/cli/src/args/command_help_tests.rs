// codechi:test zut
use super::command_help::STATE_FOLDER;
use super::{command_help, USAGE};

#[test]
fn each_command_gets_its_usage_lines() {
    assert_eq!(command_help("config"), "cctao config relocate\n");
    let lines: Vec<_> = USAGE.lines().collect();
    let cases: &[(&str, &[usize], &str)] = &[
        ("check", &[1], ""),
        ("rules", &[2, 3], ""),
        ("baseline", &[4], ""),
        ("install", &[5], STATE_FOLDER),
        ("uninstall", &[6], STATE_FOLDER),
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
