use crate::entry::too_old_why;
use crate::not_on_path_why::not_on_path_why;
use crate::types::{EngineVersion, Stop};
use rules::{Engine, Rule, RuleOutcome};

pub(crate) fn stopped(rule: &Rule, stop: Stop, versions: &[EngineVersion]) -> RuleOutcome {
    let (id, engine) = (rule.id.clone(), rule.engine);
    match stop {
        Stop::NotAvailable { why } => RuleOutcome::NotAvailable { rule: id, engine, why },
        Stop::NoCargoProject { why } => RuleOutcome::NotAvailable { rule: id, engine, why },
        Stop::NotOnPath { program } => RuleOutcome::NotAvailable { rule: id, engine, why: not_on_path_why(&program) },
        Stop::Failed { code, stderr } => RuleOutcome::Failed { rule: id, engine, code, stderr, errors: Vec::new() },
        Stop::FailedBuild { code, stderr, errors } => RuleOutcome::Failed { rule: id, engine, code, stderr, errors },
        Stop::NoFiles { .. } => RuleOutcome::Findings(Vec::new()),
        Stop::UnknownCheck { said } => {
            let why = too_old_why(engine.name(), version_of(engine, versions), &rule.check, &said);
            RuleOutcome::NotAvailable { rule: id, engine, why }
        }
        Stop::NotListed { said } => {
            let version = version_of(engine, versions).unwrap_or("(version unknown)");
            RuleOutcome::NotAvailable { rule: id, engine, why: format!("{} {version}: {said}", engine.name()) }
        }
    }
}

/// The version of `engine`: the first of `versions` for it, None when there is none or it is `None`.
fn version_of(engine: Engine, versions: &[EngineVersion]) -> Option<&str> {
    versions.iter().find(|v| v.engine == engine).and_then(|v| v.version.as_deref())
}
