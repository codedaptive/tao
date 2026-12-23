use crate::EnginePorts;
use crate::absent_at_base::absent_at_base;
use crate::link_beside_top::link_beside_top;
use crate::link_head_entries::link_head_entries;
use crate::listing_failed::listing_failed;
use crate::run_rules_versioned_at::run_rules_versioned_at;
use crate::stopped::stopped;
use crate::types::CheckedRules;
use crate::unrun::unrun;
use ports::FileKind;
use rules::{RelPath, RuleFile};
use std::path::{Path, PathBuf};

pub(crate) fn run_in_copy(
    picked: &RuleFile,
    copy: &Path,
    rel: &Path,
    only: &[RelPath],
    revision: &str,
    top: &Path,
    links: &mut Vec<PathBuf>,
    ports: EnginePorts<'_>,
) -> CheckedRules {
    let folder = copy.join(rel);
    if !ports.files.read_info(&folder).is_ok_and(|info| info.kind == FileKind::Folder) {
        return absent_at_base(picked);
    }
    if let Err(stop) = link_head_entries(top, copy, links, ports) {
        return unrun(picked, &|rule| stopped(rule, listing_failed(rule, &stop), &[]));
    }
    if let Err(stop) = link_beside_top(top, copy, links, ports.files) {
        return unrun(picked, &|rule| stopped(rule, stop.clone(), &[]));
    }
    let mut at_base = picked.clone();
    at_base.folder = folder;
    run_rules_versioned_at(&at_base, copy, only, Some(revision), ports)
}
