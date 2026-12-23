use crate::file_error_io::file_error_io;
use super::import_plan::ImportPlan;
use super::write_new::write_new;
use crate::write_through_temp::write_through_temp;
use ports::Files;
use std::io;

pub(crate) fn move_settings(files: &dyn Files, plan: &ImportPlan) -> io::Result<()> {
    let Some(cut) = &plan.cut else {
        return files.rename(&plan.settings, &plan.old).map_err(|e| {
            io::Error::new(
                file_error_io(&plan.settings, &e).kind(),
                format!("renaming {} to {}: {e}", plan.settings.display(), plan.old.display()),
            )
        });
    };
    let pieces: String = cut.pieces.iter().map(|piece| piece.bytes.as_str()).collect();
    write_new(files, &plan.old, &pieces)?;
    let kept = files.read_info(&plan.settings)
        .map_err(|e| file_error_io(&plan.settings, &e))
        .and_then(|info| write_through_temp(files, &plan.settings, cut.kept.as_bytes(), info.mode));
    if kept.is_err() {
        let _ = files.remove_temp_file(&plan.old);
    }
    kept
}
