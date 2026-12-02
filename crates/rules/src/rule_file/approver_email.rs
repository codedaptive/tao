//! `approver_email`: the approver's email in an exception's `approved`.

/// The email in `approved`, written `Name <email>` (the text between the last `<` and the first `>` after it) or as
/// the bare email; None when it holds none (SPEC-rules WO-rules-10, the approver). With a `<`, only the bracketed
/// text counts. The email, bracketed or bare, has exactly one `@`, something on each side of it, and no white space.
pub fn approver_email(approved: &str) -> Option<&str> {
    let email = match approved.rfind('<') {
        Some(open) => {
            let inside = &approved[open + 1..];
            &inside[..inside.find('>')?]
        }
        None => approved,
    };
    let (name, domain) = email.split_once('@')?;
    let bare = !name.is_empty() && !domain.is_empty() && !domain.contains('@') && !email.contains(char::is_whitespace);
    bare.then_some(email)
}
