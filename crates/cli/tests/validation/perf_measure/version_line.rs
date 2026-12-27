pub fn version_line(printed: &str) -> Option<(String, String)> {
    let line = printed.lines().find(|line| !line.trim().is_empty())?;
    let (prefix, suffix) = line.split_once('(')?;
    let mut words = prefix.split_whitespace();
    if words.next()? != "cctao" {
        return None;
    }
    let version = words.next()?;
    let (commit, _) = suffix.split_once(')')?;
    (!commit.trim().is_empty()).then(|| (version.to_owned(), commit.to_owned()))
}
