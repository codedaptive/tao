use rules::RelPath;

pub(crate) fn line_refs_resolve(path: &str, citing: &RelPath, listed: &[RelPath]) -> Vec<RelPath> {
    let dir = citing.as_str().rsplit_once('/').map_or("", |(dir, _)| dir);
    let relative = path.starts_with("./") || path.starts_with("../");
    let Some(top) = fold(if relative { dir } else { "" }, path) else { return Vec::new() };
    if path.contains('/') {
        if let Some(file) = listed.iter().find(|file| file.as_str() == top) {
            return vec![file.clone()];
        }
        if relative {
            return Vec::new();
        }
        if let Some(local) = fold(dir, path) {
            if let Some(file) = listed.iter().find(|file| file.as_str() == local) {
                return vec![file.clone()];
            }
        }
    }
    let suffix = format!("/{top}");
    let mut files: Vec<_> = listed.iter()
        .filter(|file| file.as_str() == top || file.as_str().ends_with(&suffix))
        .cloned().collect();
    files.sort();
    files.dedup();
    files
}

fn fold(dir: &str, path: &str) -> Option<String> {
    let mut parts = Vec::new();
    for part in dir.split('/').chain(path.split('/')) {
        match part {
            "" | "." => continue,
            ".." => { parts.pop()?; }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}
