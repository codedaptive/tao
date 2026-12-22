use crate::types::Stop;
use rules::{Engine, Rule};

pub(crate) fn listing_failed(rule: &Rule, stop: &Stop) -> Stop {
    match stop {
        Stop::NotOnPath { .. } if rule.engine != Engine::Git => {
            Stop::Failed { code: None, stderr: ports::RepoError::Unavailable.to_string() }
        }
        _ => stop.clone(),
    }
}
