use regex::Regex;

pub(crate) fn glob_capture(glob: &str, path: &str) -> Option<String> {
    if glob.matches("<name>").count() != 1 {
        return None;
    }
    let mut pattern = String::from(r"\A");
    let mut parts = glob.split('/').peekable();
    while let Some(part) = parts.next() {
        let more = parts.peek().is_some();
        match part {
            "**" if more => pattern.push_str("(?:[^/]+/)*"),
            "**" => pattern.push_str("(?s:.*)"),
            _ => {
                pattern.push_str(&regex::escape(part).replace(r"\*", "[^/]*")
                    .replace(r"\?", "[^/]").replace("<name>", "([^/]+)"));
                if more {
                    pattern.push('/');
                }
            }
        }
    }
    pattern.push_str(r"\z");
    Some(Regex::new(&pattern).ok()?.captures(path)?.get(1)?.as_str().to_owned())
}
