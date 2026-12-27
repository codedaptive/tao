use super::rule_yaml_why;
use crate::outside::outside;
use ports::{FileError, FileKind, Files};
use rules::RuleSetting;
use std::path::{Component, Path, PathBuf};

pub(crate) fn rule_yaml_path(
    files: &dyn Files,
    folder: &Path,
    check: &str,
    settings: &[RuleSetting],
) -> Result<(PathBuf, PathBuf), String> {
    if program_path::folder_marked(Path::new(check)) {
        return Err(rule_yaml_why(FileError::NotAFile, check));
    }
    let outside_on = settings.contains(&RuleSetting::AstGrepRuleOutsideFolder);
    let through_on = settings.contains(&RuleSetting::AstGrepRuleThroughLinks);
    let folded = program_path::folded(Path::new(check));
    let target;
    let rest = if normal_parts(&folded) {
        folded.as_path()
    } else if outside_on {
        target = program_path::folded(&folder.join(check));
        match target.strip_prefix(program_path::folded(folder)) {
            Ok(rest) if normal_parts(rest) => rest,
            _ if through_on => return follow(files, &target, check, None),
            _ => return walk_from_parent(files, &target, check),
        }
    } else {
        return Err(outside(check));
    };
    let root = files.resolve_dir(folder).map_err(|err| rule_yaml_why(err, check))?;
    if through_on {
        return follow(files, &root.join(rest), check, (!outside_on).then_some(&root));
    }
    walk(files, root, rest, check)
}

fn walk_from_parent(files: &dyn Files, target: &Path, check: &str) -> Result<(PathBuf, PathBuf), String> {
    let why = |err| rule_yaml_why(err, check);
    let Some((parent, name)) = target.parent().zip(target.file_name()) else {
        return Err(why(FileError::NotAFile));
    };
    let dir = if parent.as_os_str().is_empty() { Path::new(".") } else { parent };
    walk(files, files.resolve_dir(dir).map_err(why)?, Path::new(name), check)
}

fn normal_parts(path: &Path) -> bool {
    path.components().all(|part| matches!(part, Component::Normal(_)))
}

fn follow(files: &dyn Files, target: &Path, check: &str, root: Option<&Path>) -> Result<(PathBuf, PathBuf), String> {
    let path = files.resolve_file(target).map_err(|err| rule_yaml_why(err, check))?;
    if root.is_some_and(|root| !path.starts_with(root)) {
        return Err(outside(check));
    }
    let parent = path.parent().ok_or_else(|| rule_yaml_why(FileError::NotAFile, check))?;
    Ok((parent.to_path_buf(), path))
}

fn walk(files: &dyn Files, root: PathBuf, rest: &Path, check: &str) -> Result<(PathBuf, PathBuf), String> {
    let mut path = root.clone();
    for part in rest.components() {
        path.push(part);
        if files.read_link_info(&path).map_err(|err| rule_yaml_why(err, check))?.kind == FileKind::Link {
            return Err(format!(
                "ast-grep rule {check} meets a link: cctao opens a rule YAML without following links (override: {})",
                RuleSetting::AstGrepRuleThroughLinks.name()
            ));
        }
    }
    Ok((root, path))
}
