use std::collections::BTreeMap;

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

fn range(text: &str) -> Option<(u32, u32)> {
    match text.split_once(',') {
        Some((start, count)) => Some((number(start)?, number(count)?)),
        None => Some((number(text)?, 1)),
    }
}

fn number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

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
