use regex::Regex;
use rules::Scope;

#[derive(Debug)]
pub(crate) struct ChangeAdds {
    pub(crate) changed: Scope,
    pub(crate) adds: Vec<Regex>,
}
