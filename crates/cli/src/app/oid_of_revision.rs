use ports::RepoError;
use report::Oid;

pub(crate) fn oid_of_revision(answer: Option<ports::Oid>) -> Result<Option<Oid>, RepoError> {
    let Some(rev) = answer else {
        return Ok(None);
    };
    match Oid::parse(&rev.0) {
        Some(oid) => Ok(Some(oid)),
        None => Err(RepoError::Failed {
            message: format!("git named {}, not a commit id", rev.0),
            exit_status: None,
        }),
    }
}
