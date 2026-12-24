// codechi:test zut
use super::{command_help, USAGE};

#[test]
fn each_command_gets_its_usage_lines() {
    let lines: Vec<_> = USAGE.lines().collect();
    let cases: &[(&str, &[usize])] = &[
        ("check", &[1]),
        ("rules", &[2, 3]),
        ("baseline", &[4]),
        ("install", &[5]),
        ("uninstall", &[6]),
        ("state", &[7, 8]),
        ("stats", &[9]),
        ("stat", &[]),
        ("import", &[10]),
        ("help", &[11]),
        ("--version", &[12]),
        ("frobnicate", &[]),
    ];
    for &(word, indices) in cases {
        let expected: String = indices.iter().map(|&i| format!("{}\n", lines[i])).collect();
        assert_eq!(command_help(word), expected, "{word}");
    }
}
