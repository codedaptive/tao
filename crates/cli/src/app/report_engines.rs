use engines::Availability;
use rules::Engine;

pub(crate) fn report_engines(
    engines: Vec<engines::EngineVersion>,
    availability: &dyn Fn(Engine) -> Availability,
) -> Vec<report::EngineVersion> {
    engines
        .into_iter()
        .filter(|one| {
            engines::entry_of(one.engine).version.is_some()
                && availability(one.engine) == Availability::Available
        })
        .map(|one| {
            let tested = one.version.as_deref().and_then(|v| engines::tested_line(one.engine, v)).is_some();
            report::EngineVersion::new(one.engine, one.version).with_tested(tested)
        })
        .collect()
}
