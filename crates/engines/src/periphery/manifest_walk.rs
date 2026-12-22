use super::{answered, dump_package_cmd, local_dependencies, package_subject, remote_dependencies};
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::Stop;
use ports::Files;
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};

pub(crate) fn manifest_walk(root: &Path, top: &Path, scratch: &Path, host: &Host) -> Result<(), Stop> {
    let mut visited = HashSet::from([root.to_path_buf()]);
    let mut queue = VecDeque::from([root.to_path_buf()]);
    let mut n = 0;
    while let Some(package) = queue.pop_front() {
        let build = if package == root {
            scratch.join("build")
        } else {
            n += 1;
            scratch.join(format!("dep-{n}"))
        };
        let subject = package_subject(&package, root, top);
        let dump = answered(&dump_package_cmd(&package, &build), host)?;
        let remote = remote_dependencies(&dump).map_err(|err| parse_failed(&dump, err))?;
        if !remote.is_empty() {
            return Err(Stop::NotAvailable {
                why: format!(
                    "{subject} depends on {}, which cctao would have to fetch: cctao never fetches packages, so Periphery cannot build it here",
                    remote.join(", ")
                ),
            });
        }
        for path in local_dependencies(&dump).map_err(|err| parse_failed(&dump, err))? {
            let local = vouched(&path, &subject, top, host.ports.files)?;
            if visited.insert(local.clone()) {
                queue.push_back(local);
            }
        }
    }
    Ok(())
}

fn vouched(path: &Path, subject: &str, top: &Path, files: &dyn Files) -> Result<PathBuf, Stop> {
    let local = files.resolve_dir(path).map_err(|_| Stop::NotAvailable {
        why: format!(
            "{subject} depends on the local package {}, which does not resolve: cctao cannot vouch for it, so Periphery cannot build it here",
            path.display()
        ),
    })?;
    if !local.starts_with(top) {
        return Err(Stop::NotAvailable {
            why: format!(
                "{subject} depends on the local package {}, outside the repository: cctao cannot vouch for it, so Periphery cannot build it here",
                local.display()
            ),
        });
    }
    Ok(local)
}
