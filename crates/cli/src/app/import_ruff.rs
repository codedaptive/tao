//! `import_ruff`: `cctao import ruff` and `--dry-run`, from the rule file to the exit code (SPEC-engine-settings, 2);
//! both refuse, changing nothing, settings ruff rejects or cannot be run to judge.
//! No sibling ZUT: it reads and writes the project's files and the record on the disk (rule 11); the ZITs in
//! integration/import_restore_tests.rs cover it.

use super::import_done_text::import_done_text;
use super::import_failure::ImportFailure;
use super::imports_path::imports_path;
use super::plan_import::plan_import;
use super::write_import::write_import;
use super::write_problems::write_problems;
use super::write_usage_error::write_usage_error;
use crate::output::import_preview_text;
use crate::UsageError;
use engines::ruff::SettingsVerdict;
use rules::RuleFile;
use std::io::Write;
use std::path::Path;

/// Imports the project's ruff settings into the rule file at `rules`, `top` being the repository's top, judging the
/// settings file found with `settings_verdict` (ruff's verdict, `plan_import`). With `write`, the record goes under its
/// home folder at its time; without it, a dry run. The rule file not reading before anything is written is
/// `write_problems` on `out`, exit 2, as for any subcommand. Every failure after that is exit 2 on `err`: a refusal of
/// `plan_import` (a settings verdict other than `Accepted` among them, the dry run's too), or a failed write of `write_import` (every write undone), as
/// `write_usage_error` prints it; the edited rule file not reading back (its text put back) as `write_problems`
/// prints it. A dry run is `import_preview_text` on `out` and exit 0, nothing written; else the writes and
/// `import_done_text` on `out`, exit 0. Write errors on `out` and `err` are ignored.
pub(crate) fn import_ruff(
    rules: &Path,
    top: &Path,
    write: Option<(&Path, u64)>,
    settings_verdict: &dyn Fn(&Path) -> SettingsVerdict,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let rule_file = match RuleFile::read(rules) {
        Ok(rule_file) => rule_file,
        Err(problems) => return write_problems(rules, &problems, false, out),
    };
    let plan = match plan_import(rules, &rule_file, top, settings_verdict) {
        Ok(plan) => plan,
        Err(e) => {
            write_usage_error(err, &e);
            return 2;
        }
    };
    let Some((home, now)) = write else {
        let (settings, old) = (plan.settings.as_path(), plan.old.as_path());
        let _ = out.write_all(
            import_preview_text(
                rules,
                &plan.edit,
                plan.tao_ruff.as_ref().map(|(file, text)| (file.as_path(), text.as_str())),
                plan.cut.is_none().then_some((settings, old)),
                plan.cut.as_ref().map(|cut| (settings, old, cut.pieces.as_slice())),
                (settings, &plan.not_read),
                &plan.planned.not_carried,
            )
            .as_bytes(),
        );
        return 0;
    };
    match write_import(&plan, home, now) {
        Ok(_) => {
            let _ = out.write_all(import_done_text(&plan, &imports_path(home)).as_bytes());
            0
        }
        Err(ImportFailure::Problems(problems)) => write_problems(rules, &problems, false, err),
        Err(ImportFailure::Failed(what)) => {
            let fix = "Fix the cause above, then import again: what the import wrote is undone.".to_string();
            write_usage_error(err, &UsageError { what, fix });
            2
        }
    }
}
