use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub fn layer_judge(metadata_json: &str, allowlist: &[(&str, &str)]) -> Vec<String> {
    let metadata = match serde_json::from_str::<Value>(metadata_json) {
        Ok(value) => value,
        Err(reason) => return vec![format!("cargo metadata output unreadable: {reason}")],
    };
    let Some(packages) = metadata["packages"].as_array() else {
        return vec!["cargo metadata output unreadable: missing packages array".into()];
    };
    let mut findings = Vec::new();
    let kinds = member_kinds(packages, &mut findings);
    let breaches = disallowed_edges(packages, &kinds);
    for &(from, to) in &breaches {
        if !allowlist.contains(&(from, to)) {
            findings.push(format!(
                "{from} ({}) may not depend on {to} ({})",
                kinds[from], kinds[to]
            ));
        }
    }
    for &(from, to) in allowlist {
        if !breaches.contains(&(from, to)) {
            findings.push(format!("allowlist row {from} -> {to} is no longer a breach; remove it"));
        }
    }
    findings.sort();
    findings
}

fn member_kinds<'a>(packages: &'a [Value], findings: &mut Vec<String>) -> HashMap<&'a str, &'a str> {
    let mut kinds = HashMap::from([("ccvcslib", "implementation")]);
    for package in packages {
        let name = package["name"].as_str().unwrap();
        match package["metadata"]["tao"]["kind"].as_str() {
            Some(kind @ ("data" | "pure" | "interface" | "logic" | "implementation" | "program")) => {
                kinds.insert(name, kind);
            }
            Some(kind) => findings.push(format!("{name} states an unknown kind \"{kind}\"")),
            None => findings.push(format!("{name} states no kind in [package.metadata.tao]")),
        }
    }
    kinds
}

fn disallowed_edges<'a>(packages: &'a [Value], kinds: &HashMap<&str, &str>) -> HashSet<(&'a str, &'a str)> {
    let mut breaches = HashSet::new();
    for package in packages {
        let from = package["name"].as_str().unwrap();
        let Some(&source) = kinds.get(from) else { continue };
        for dep in package["dependencies"].as_array().into_iter().flatten() {
            if dep.get("kind") != Some(&Value::Null) {
                continue;
            }
            let to = dep["name"].as_str().unwrap();
            let Some(&target) = kinds.get(to) else { continue };
            let allowed = match source {
                "program" => true,
                "logic" => matches!(target, "data" | "pure" | "interface"),
                "implementation" => matches!(target, "data" | "pure" | "interface") || to == "ccvcslib",
                "pure" | "interface" => target == "data",
                _ => false,
            };
            if !allowed {
                breaches.insert((from, to));
            }
        }
    }
    breaches
}
