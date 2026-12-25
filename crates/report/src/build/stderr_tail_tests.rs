// codechi:test zut

use super::stderr_tail;

#[test]
fn twenty_five_lines_keep_lines_six_to_twenty_five() {
    let stderr: String = (1..=25).map(|n| format!("line{n}\n")).collect();
    let tail = stderr_tail(&stderr, &[]);
    let kept: Vec<&str> = tail.lines().collect();
    assert_eq!(kept.len(), 20);
    assert_eq!(kept[0], "line6");
    assert_eq!(kept[19], "line25");
    assert!(tail.starts_with("line6\nline7\n"));
    assert!(tail.ends_with("line24\nline25"));
}

#[test]
fn three_lines_are_kept_whole() {
    assert_eq!(stderr_tail("a\nb\nc", &[]), "a\nb\nc");
}

#[test]
fn a_trailing_newline_is_not_kept() {
    assert_eq!(stderr_tail("a\nb\nc\n", &[]), "a\nb\nc");
}

#[test]
fn empty_stays_empty() {
    assert_eq!(stderr_tail("", &[]), "");
}

#[test]
fn errors_follow_the_stderr_tail_uncut() {
    let numbered = |word: &str, range: std::ops::RangeInclusive<u32>| -> Vec<String> {
        range.map(|n| format!("{word}{n}")).collect()
    };
    let forty_five = [numbered("line", 11..=30), numbered("err", 1..=25)].concat();
    assert_eq!(forty_five.len(), 45);
    let rows = [
        (
            "thirty lines and twenty-five errors",
            numbered("line", 1..=30).join("\n") + "\n",
            numbered("err", 1..=25),
            forty_five.join("\n"),
        ),
        ("empty stderr", String::new(), numbered("e", 1..=2), "e1\ne2".to_string()),
        ("short stderr", "a\nb\n".to_string(), vec!["x".to_string()], "a\nb\nx".to_string()),
    ];
    for (name, stderr, errors, want) in rows {
        assert_eq!(stderr_tail(&stderr, &errors), want, "{name}");
    }
}
