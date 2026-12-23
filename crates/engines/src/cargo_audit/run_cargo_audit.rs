use super::{advisory_db, cargo_audit_cmd, known_advisory};
use crate::check_run::check_run;
use crate::entry::Entry;
use crate::host::Host;
use crate::parse_failed::parse_failed;
use crate::types::{Hit, Stop};
use crate::HOME_VAR;
use rules::Rule;
use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn run_cargo_audit(entry: &Entry, rule: &Rule, folder: &Path, host: &Host) -> Result<Vec<Hit>, Stop> {
    let db = advisory_db(HOME_VAR, |name| host.ports.vars.get(name).map(OsStr::to_os_string))?;
    if !host.ports.files.read_info(&db.join("crates")).is_ok_and(|info| info.kind == ports::FileKind::Folder) {
        return Err(Stop::NotAvailable {
            why: format!(
                "no advisory database at {}: fetch it with `cargo audit update-db --db {}` (cctao never fetches it)",
                db.display(),
                db.display()
            ),
        });
    }
    if rule.check.starts_with("RUSTSEC-") && !known_advisory(&db, &rule.check, host.ports.files) {
        return Err(Stop::UnknownCheck {
            said: format!("{} is not in the advisory database at {}", rule.check, db.display()),
        });
    }
    let out = check_run(&cargo_audit_cmd(&db, folder), host, rule)?;
    (entry.read)(&out, &rule.check, folder, folder).map_err(|err| parse_failed(&out, err))
}
