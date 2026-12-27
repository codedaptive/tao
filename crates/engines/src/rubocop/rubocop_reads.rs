use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use crate::var_names::{HOME, XDG_CONFIG_HOME};
use rules::Rule;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn rubocop_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let exists = |path: &PathBuf| config_there(path, at.fs);
    if let Some(config) = &rule.config {
        return held_reads([crate::joined_unless_rooted::joined_unless_rooted(at.folder, config)], at.fs);
    }
    let root = ["Gemfile", "gems.rb"].iter().find_map(|name| {
        at.folder.ancestors().filter(|dir| exists(&dir.join(name))).last()
    });
    let mut reads = BTreeSet::new();
    let dirs: BTreeSet<_> = at.files.iter().filter_map(|file| Path::new(file.as_str()).parent()).collect();
    for dir in dirs {
        reads.extend(dir.ancestors().take_while(|p| !p.as_os_str().is_empty())
            .filter_map(Path::to_str).map(|p| program_path::joined_parts(at.folder, p).join(".rubocop.yml")).find(exists));
    }
    let project = at.folder.ancestors().take_while(|dir| root.is_none_or(|base| dir.starts_with(base)))
        .map(|dir| dir.join(".rubocop.yml"));
    let dot_config = root.into_iter().flat_map(|base| [
        base.join(".config").join(".rubocop.yml"), base.join(".config").join("rubocop").join("config.yml"),
    ]);
    let home = (at.env)(HOME).map(PathBuf::from);
    let xdg = (at.env)(XDG_CONFIG_HOME).map(|dir| crate::joined_unless_rooted::joined_unless_rooted(at.folder, &dir)).or_else(|| Some(home.as_ref()?.join(".config")));
    let user = home.map(|dir| dir.join(".rubocop.yml")).into_iter()
        .chain(xdg.map(|dir| dir.join("rubocop").join("config.yml")));
    reads.extend(project.chain(dot_config).chain(user).find(exists));
    held_reads(reads, at.fs)
}
