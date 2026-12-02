//! `field_loosenings`: how a change loosened, or may have loosened, one rule's check, engine, config, kind and
//! `only_with_base`.

use super::LooseningKind::{CheckChanged, ConfigChanged, EngineChanged, KindToSecurity, OnlyWithBaseAdded};
use super::rule_loosening::rule_loosening;
use super::Loosening;
use crate::{Kind, Rule};

/// Compares one rule at the base and now and pushes onto `found`, in this order: CheckChanged when `check` differs
/// (before and after the checks); EngineChanged when `engine` differs (the engines' rule-file names); ConfigChanged
/// when `config` differs (the configs, None where absent); KindToSecurity when `kind` moved from quality to security;
/// OnlyWithBaseAdded when `only_with_base` moved from false to true. The moves back give nothing.
pub(super) fn field_loosenings(base: &Rule, now: &Rule, found: &mut Vec<Loosening>) {
    if base.check != now.check {
        found.push(rule_loosening(CheckChanged, base, Some(base.check.clone()), Some(now.check.clone())));
    }
    if base.engine != now.engine {
        let (before, after) = (base.engine.name().to_string(), now.engine.name().to_string());
        found.push(rule_loosening(EngineChanged, base, Some(before), Some(after)));
    }
    if base.config != now.config {
        found.push(rule_loosening(ConfigChanged, base, base.config.clone(), now.config.clone()));
    }
    if base.kind == Kind::Quality && now.kind == Kind::Security {
        found.push(rule_loosening(KindToSecurity, base, Some("quality".to_string()), Some("security".to_string())));
    }
    if !base.only_with_base && now.only_with_base {
        found.push(rule_loosening(OnlyWithBaseAdded, base, None, None));
    }
}
