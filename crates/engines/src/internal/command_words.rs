//! `command_words`: a compile database's `command` string split into words as clang splits it.

use std::iter::repeat_n;

/// `command` split into words by clang's rules for a JSON compilation database's `command`: unix rules when
/// `windows` is false, MSVC rules when it is true.
pub(crate) fn command_words(command: &str, windows: bool) -> Vec<String> {
    if windows { windows_words(command) } else { unix_words(command) }
}

/// Unix rules (clang's unescapeCommandLine): whitespace separates words; outside quotes a backslash makes the next
/// character literal; `'...'` is literal; `"..."` keeps its text with a backslash escaping the next character;
/// quoted text joins the text beside it, and an empty quoted word is a word.
fn unix_words(command: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            words.extend(word.take());
            continue;
        }
        let text = word.get_or_insert_with(String::new);
        match c {
            '\\' => text.extend(chars.next()),
            '\'' => text.extend(chars.by_ref().take_while(|&n| n != '\'')),
            '"' => {
                while let Some(n) = chars.next().filter(|&n| n != '"') {
                    text.extend(if n == '\\' { chars.next() } else { Some(n) });
                }
            }
            _ => text.push(c),
        }
    }
    words.extend(word);
    words
}

/// MSVC rules (clang's TokenizeWindowsCommandLine): whitespace outside quotes separates words; `"` starts or ends
/// quoting, and inside quotes `""` is a literal `"`; 2n backslashes before a `"` give n backslashes and the quote
/// acts, 2n+1 give n backslashes and a literal `"`; other backslashes are literal.
fn windows_words(command: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quoted = false;
    let mut chars = command.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() && !quoted {
            words.extend(word.take());
            continue;
        }
        let text = word.get_or_insert_with(String::new);
        match c {
            '\\' => {
                let mut count = 1;
                while chars.next_if_eq(&'\\').is_some() {
                    count += 1;
                }
                if chars.peek() != Some(&'"') {
                    text.extend(repeat_n('\\', count));
                    continue;
                }
                text.extend(repeat_n('\\', count / 2));
                if count % 2 == 1 {
                    text.push('"');
                    chars.next();
                }
            }
            '"' if quoted && chars.next_if_eq(&'"').is_some() => text.push('"'),
            '"' => quoted = !quoted,
            _ => text.push(c),
        }
    }
    words.extend(word);
    words
}
