use super::shebang_line;

const SHELLS: [&[u8]; 4] = [b"sh", b"bash", b"dash", b"ksh"];

const ENV_VALUE_FLAGS: [&[u8]; 3] = [b"-u", b"-C", b"-P"];

pub(crate) fn is_shell_shebang(head: &[u8]) -> bool {
    let Some(line) = shebang_line(head) else {
        return false;
    };
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    let Some(rest) = line.strip_prefix(b"#!") else {
        return false;
    };
    let mut words = rest.split(u8::is_ascii_whitespace).filter(|word| !word.is_empty());
    let Some(first) = words.next() else {
        return false;
    };
    if is_shell(first) {
        return true;
    }
    last_part(first) == b"env" && env_command(words).is_some_and(is_shell)
}

fn env_command<'a>(mut words: impl Iterator<Item = &'a [u8]>) -> Option<&'a [u8]> {
    while let Some(word) = words.next() {
        if !word.starts_with(b"-") {
            return Some(word);
        }
        if ENV_VALUE_FLAGS.contains(&word) {
            words.next();
        }
    }
    None
}

fn is_shell(word: &[u8]) -> bool {
    SHELLS.contains(&last_part(word))
}

fn last_part(word: &[u8]) -> &[u8] {
    word.rsplit(|&b| b == b'/').next().unwrap_or(word)
}
