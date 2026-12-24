use super::config_why;
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};

pub(crate) fn extend_chain<'a>(
    folder: &'a Path,
    config: Option<&str>,
    read: &'a dyn Fn(&Path) -> Option<String>,
) -> impl Iterator<Item = (PathBuf, Option<String>)> + 'a {
    let mut queue = VecDeque::from([config.unwrap_or(super::GITLEAKS_CONFIG).to_string()]);
    let mut seen = HashSet::new();
    std::iter::from_fn(move || loop {
        let name = queue.pop_front()?;
        let path = folder.join(&name);
        if !seen.insert(path.clone()) {
            continue;
        }
        let Some(text) = read(&path) else { continue };
        match config_why(&name, &text) {
            Ok(extends) => queue.extend(extends),
            Err(why) => {
                queue.clear();
                return Some((path, Some(why)));
            }
        }
        return Some((path, None));
    })
}
