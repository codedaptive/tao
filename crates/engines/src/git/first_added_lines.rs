//! `first_added_lines`: each file's first added line, read from the zero-context patch ccvcslib's `changes` returns.

use std::collections::BTreeMap;

/// Each file the patch adds lines to, mapped to the new-file start line of its first hunk whose new count is above 0
/// (a count left out is 1). The patch is ccvcslib's `changes` patch: `git -c core.quotePath=false diff --unified=0
/// --inter-hunk-context=0 --no-color --no-ext-diff --no-textconv --find-renames --relative --src-prefix=a/
/// --dst-prefix=b/ <rev> --`. A file is named on its `+++ b/<path>` line; a C-quoted name (`"b/..."`) is unquoted
/// (`\\ \" \a \b \f \n \r \t \v` and three-digit octal bytes, the bytes then read as UTF-8), and one trailing tab,
/// which git adds after a name holding a space, is dropped.
///
/// Absent: a deleted file (`+++ /dev/null`), a file git prints with no `+++` line (a pure rename, binary, mode-only, a
/// new empty file) and a file whose hunks only remove lines. Each hunk's body is stepped over by its counts, a `\ No
/// newline at end of file` line not counted, so a body line reading `+++ x` or `@@ ` is never read as a header.
/// None when the patch is malformed: a bad hunk header, a bad quoted name, a body cut short, or a `+++` name that is
/// neither `/dev/null` nor starts with `b/`.
pub(crate) fn first_added_lines(patch: &str) -> Option<BTreeMap<String, u32>> {
    let mut first: BTreeMap<String, u32> = BTreeMap::new();
    let mut current: Option<String> = None;
    let mut lines = patch.split('\n');
    while let Some(line) = lines.next() {
        if let Some(name) = line.strip_prefix("+++ ") {
            current = file_name(name)?;
        } else if line.starts_with("@@ ") {
            let (old_count, start, new_count) = hunk_header(line)?;
            if let Some(name) = current.as_ref().filter(|_| new_count > 0) {
                first.entry(name.clone()).or_insert(start);
            }
            skip_body(&mut lines, old_count.checked_add(new_count)?)?;
        }
    }
    Some(first)
}

/// The path on a `+++ ` line: `Some(None)` for `/dev/null`, `None` when the name is malformed.
fn file_name(name: &str) -> Option<Option<String>> {
    let name = name.strip_suffix('\t').unwrap_or(name);
    if name == "/dev/null" {
        return Some(None);
    }
    let unquoted = match name.strip_prefix('"') {
        Some(quoted) => String::from_utf8(unquote(quoted.as_bytes())?).ok()?,
        None => name.to_string(),
    };
    unquoted.strip_prefix("b/").map(|path| Some(path.to_string()))
}

/// The bytes of a C-quoted name whose opening quote is already cut; None with no closing quote, text after it, an
/// unknown escape or a bad octal.
fn unquote(mut rest: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        match rest {
            [] => return None,
            [b'"', after @ ..] => return after.is_empty().then_some(out),
            [b'\\', after @ ..] => {
                let (byte, tail) = unescape(after)?;
                out.push(byte);
                rest = tail;
            }
            [byte, after @ ..] => {
                out.push(*byte);
                rest = after;
            }
        }
    }
}

/// The byte one escape stands for and the text after it; `text` starts just after the backslash. Octal stops at
/// `\377`, the largest byte.
fn unescape(text: &[u8]) -> Option<(u8, &[u8])> {
    let byte = match text {
        [b'a', ..] => 0x07,
        [b'b', ..] => 0x08,
        [b't', ..] => b'\t',
        [b'n', ..] => b'\n',
        [b'v', ..] => 0x0B,
        [b'f', ..] => 0x0C,
        [b'r', ..] => b'\r',
        [b'"', ..] => b'"',
        [b'\\', ..] => b'\\',
        [high @ b'0'..=b'3', mid @ b'0'..=b'7', low @ b'0'..=b'7', after @ ..] => {
            return Some((((high - b'0') << 6) | ((mid - b'0') << 3) | (low - b'0'), after));
        }
        _ => return None,
    };
    Some((byte, &text[1..]))
}

/// `(old_count, new_start, new_count)` from `@@ -a[,b] +c[,d] @@[ section]`, or None when the line is not one.
fn hunk_header(line: &str) -> Option<(u32, u32, u32)> {
    let rest = line.strip_prefix("@@ -")?;
    let (old, rest) = rest.split_once(' ')?;
    let (new, tail) = rest.strip_prefix('+')?.split_once(' ')?;
    if tail != "@@" && !tail.starts_with("@@ ") {
        return None;
    }
    let (_, old_count) = range(old)?;
    let (new_start, new_count) = range(new)?;
    Some((old_count, new_start, new_count))
}

/// `start[,count]` as `(start, count)`, the count 1 when left out.
fn range(text: &str) -> Option<(u32, u32)> {
    match text.split_once(',') {
        Some((start, count)) => Some((number(start)?, number(count)?)),
        None => Some((number(text)?, 1)),
    }
}

/// A number of ASCII digits only: `str::parse` alone would also take a sign.
fn number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// Steps over `count` body lines; a line starting `\` is not counted. With `--unified=0` every body line starts `+`
/// or `-`, so an empty line or the end of the patch inside a body means it was cut short: None.
fn skip_body<'a>(lines: &mut impl Iterator<Item = &'a str>, count: u32) -> Option<()> {
    let mut left = count;
    while left > 0 {
        let line = lines.next().filter(|line| !line.is_empty())?;
        if !line.starts_with('\\') {
            left -= 1;
        }
    }
    Some(())
}
