use crate::outside::outside;
use ports::FileError;
use rules::RuleSetting;

pub(crate) fn rule_yaml_why(err: FileError, check: &str) -> String {
    match err {
        FileError::Outside => outside(check),
        FileError::Link | FileError::Changed | FileError::NotAFolder => {
            format!("ast-grep rule {check} changed while it was opened")
        }
        FileError::HardLinked => format!(
            "ast-grep rule {check} has more than one hard link: cctao reads a rule YAML only when its folder holds \
             the only link (override: {})",
            RuleSetting::AstGrepRuleHardLinked.name()
        ),
        FileError::NotAFile => format!("ast-grep rule {check} is not a regular file"),
        _ => format!("cannot read ast-grep rule {check}: {err}"),
    }
}
