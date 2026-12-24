// codechi:test zut
//! ZUT for first_added_lines.rs.
//!
//! fixtures/patch_git_2_56_0.txt is the exact output of git 2.56.0 (`git version 2.56.0`, macOS) in a scratch
//! repository made by:
//!
//! ```text
//! git init -q -b main . && git config user.email t@t && git config user.name t
//! printf 'l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\n' > modified.txt
//! printf 'a\nb\nc\nd\n' > removed.txt
//! printf 'gone\n' > deleted.txt
//! printf 'p1\np2\np3\np4\np5\np6\np7\np8\np9\np10\n' > pure_old.txt
//! printf 'r1\nr2\nr3\nr4\nr5\nr6\nr7\nr8\nr9\nr10\n' > edit_old.txt
//! printf 'bin\000ary\001' > binary.dat
//! printf 's1\ns2\n' > 'with space.txt'
//! printf 'q1\nq2\n' > "$(printf 'quo"te\tname.txt')"
//! printf 't1\nt2\n' > tricky.txt
//! git add -A && git commit -q -m base && BASE=$(git rev-parse HEAD)
//! printf 'l1\nl2\nNEW3\nl3\nl4\nl5\nl6\nNEW8\nl7\nl8\n' > modified.txt
//! printf 'a\nd\n' > removed.txt
//! rm deleted.txt
//! printf 'n1\nn2\n' > new.txt
//! git mv pure_old.txt pure_new.txt
//! git mv edit_old.txt edit_new.txt
//! printf 'r1\nr2\nr3\nr4\nR5\nr6\nr7\nr8\nr9\nr10\n' > edit_new.txt
//! printf 'bin\000ARY\002' > binary.dat
//! printf 's1\ns2\ns3\n' > 'with space.txt'
//! printf 'q1\nq2\nq3\n' > "$(printf 'quo"te\tname.txt')"
//! printf 't1\n++ x\n@ y\nt2\n' > tricky.txt
//! git add -A
//! git -c core.quotePath=false diff --unified=0 --inter-hunk-context=0 --no-color --no-ext-diff --no-textconv \
//!   --find-renames --relative --src-prefix=a/ --dst-prefix=b/ "$BASE" -- > patch_git_2_56_0.txt
//! ```

use super::first_added_lines;
use std::collections::BTreeMap;

const PATCH: &str = include_str!("fixtures/patch_git_2_56_0.txt");

#[test]
fn reads_each_files_first_added_line_from_gits_patch() {
    let first = first_added_lines(PATCH).expect("git's own patch parses");
    let cases: [(&str, Option<u32>); 13] = [
        ("modified.txt", Some(3)),
        ("removed.txt", None),
        ("deleted.txt", None),
        ("new.txt", Some(1)),
        ("pure_old.txt", None),
        ("pure_new.txt", None),
        ("edit_old.txt", None),
        ("edit_new.txt", Some(5)),
        ("binary.dat", None),
        ("with space.txt", Some(3)),
        ("quo\"te\tname.txt", Some(3)),
        ("tricky.txt", Some(2)),
        ("x", None),
    ];
    for (path, line) in cases {
        assert_eq!(first.get(path).copied(), line, "{path:?}");
    }
    assert_eq!(first.len(), 6, "{first:?}");
}

#[test]
fn reads_hand_written_patches() {
    let cases: [(&str, &str, Option<Vec<(&str, u32)>>); 17] = [
        ("hunk start exceeds u32", "+++ b/a\n@@ -0,0 +4294967296 @@\n+x\n", None),
        ("body count exceeds u32", "+++ b/a\n@@ -1,4294967295 +1 @@\n", None),
        ("omitted counts", "+++ b/a\n@@ -3 +4 @@\n-x\n+y\n", Some(vec![("a", 4)])),
        (
            "a removing hunk before the first adding one",
            "+++ b/a\n@@ -2 +1,0 @@\n-x\n@@ -5,0 +5,2 @@\n+p\n+q\n",
            Some(vec![("a", 5)]),
        ),
        (
            "no-newline lines are not counted",
            "+++ b/a\n@@ -1 +1 @@\n-x\n\\ No newline at end of file\n+y\n\\ No newline at end of file\n+++ b/c\n@@ -0,0 +7 @@\n+z\n",
            Some(vec![("a", 1), ("c", 7)]),
        ),
        ("octal bytes read as UTF-8", "+++ \"b/caf\\303\\251\"\n@@ -0,0 +2 @@\n+x\n", Some(vec![("café", 2)])),
        (
            "every letter escape",
            "+++ \"b/\\a\\b\\f\\n\\r\\v\\\\\"\n@@ -0,0 +1 @@\n+x\n",
            Some(vec![("\u{7}\u{8}\u{c}\n\r\u{b}\\", 1)]),
        ),
        ("an empty patch", "", Some(vec![])),
        ("a bad hunk number", "+++ b/a\n@@ -1 +x @@\n+a\n", None),
        ("a signed hunk number", "+++ b/a\n@@ -1 +-1 @@\n+a\n", None),
        ("a hunk header with no closing @@", "+++ b/a\n@@ -1 +1\n-a\n+b\n", None),
        ("an unknown escape", "+++ \"b/a\\q\"\n", None),
        ("a quoted name with no closing quote", "+++ \"b/a\n", None),
        ("a body cut short by the end", "+++ b/a\n@@ -0,0 +1,2 @@\n+a\n", None),
        ("a body cut short by an empty line", "+++ b/a\n@@ -0,0 +1,2 @@\n+a\n\n+b\n", None),
        ("a name without b/", "+++ a/x\n@@ -0,0 +1 @@\n+x\n", None),
        ("a quoted name that is not UTF-8", "+++ \"b/\\377\"\n@@ -0,0 +1 @@\n+x\n", None),
    ];
    for (name, patch, expected) in cases {
        let expected: Option<BTreeMap<String, u32>> =
            expected.map(|files| files.into_iter().map(|(path, line)| (path.to_string(), line)).collect());
        assert_eq!(first_added_lines(patch), expected, "{name}");
    }
}
