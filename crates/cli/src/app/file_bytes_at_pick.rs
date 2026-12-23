use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::file_bytes_pick::file_bytes_pick;
use ports::RepoError;
use report::Oid;

pub(super) fn file_bytes_at_pick(
    steps: &[CommitStep],
    base_oid: &Oid,
    bytes: &dyn Fn(&Oid) -> Result<Option<Vec<u8>>, RepoError>,
) -> Result<CommitPick, RepoError> {
    let at_steps = steps
        .iter()
        .map(|step| Ok((bytes(&step.id)?, step.parent.as_ref().map(bytes).transpose()?.flatten())))
        .collect::<Result<Vec<_>, RepoError>>()?;
    Ok(file_bytes_pick(steps, &bytes(base_oid)?, &at_steps))
}
