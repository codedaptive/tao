// codechi:test zut

use super::pmd_version;
use procio::Output;

#[test]
fn pmd_version_reads_the_pmd_line_past_the_banner() {
    let real: &[u8] = include_bytes!("fixtures/version.txt");
    let rows: [(&str, Option<i32>, &[u8], Option<&str>); 6] = [
        ("first of two PMD lines", Some(0), b"PMD 7.29.0 (build)\nPMD 7.30.0\n", Some("7.29.0")),
        ("bare PMD", Some(0), b"PMD\n", None),
        ("PMD followed only by spaces", Some(0), b"PMD  \n", None),
        ("the real output", Some(0), real, Some("7.29.0")),
        ("a failed probe", Some(1), real, None),
        ("no PMD line", Some(0), b"Java version: 27.0.1.1\n", None),
    ];
    let mut failures = Vec::new();
    for (name, code, stdout, want) in rows {
        let out = Output { code, stdout: stdout.to_vec(), stderr: Vec::new() };
        let got = pmd_version(&out);
        if got.as_deref() != want {
            failures.push(format!("{name}: got {got:?}, wanted {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
