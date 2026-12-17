use super::scope_build::one_glob;

const NAME: &str = "<name>";

pub fn glob_capture(glob: &str, path: &str) -> Option<String> {
    if path.contains('\0') || glob.matches(NAME).count() != 1 || !is_placeholder(glob) {
        return None;
    }
    if !one_glob(&glob.replacen(NAME, "?*", 1)).ok()?.compile_matcher().is_match(path) {
        return None;
    }
    let matcher = one_glob(&glob.replacen(NAME, "\0", 1)).ok()?.compile_matcher();
    let mut candidate = String::with_capacity(path.len());
    let mut component_end = path.len();
    for (start, ch) in path.char_indices().rev() {
        if ch == '/' {
            component_end = start;
            continue;
        }
        candidate.clear();
        candidate.push_str(&path[..start]);
        candidate.push('\0');
        for (offset, last) in path[start..component_end].char_indices().rev() {
            let end = start + offset + last.len_utf8();
            candidate.truncate(start + 1);
            candidate.push_str(&path[end..]);
            if matcher.is_match(&candidate) {
                return Some(path[start..end].to_owned());
            }
        }
    }
    None
}

fn is_placeholder(glob: &str) -> bool {
    let mut chars = glob.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '\\' => {
                chars.next();
            }
            '[' => {
                chars.next_if(|(_, c)| matches!(c, '!' | '^'));
                chars.next_if(|(_, c)| *c == ']');
                chars.find(|(_, c)| *c == ']');
            }
            '<' if glob[index..].starts_with(NAME) => return true,
            _ => {}
        }
    }
    false
}
