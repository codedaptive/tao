use globset::GlobBuilder;

pub(super) fn one_glob(g: &str) -> Result<globset::Glob, String> {
    GlobBuilder::new(g)
        .literal_separator(true)
        .build()
        .map_err(|e| format!("bad glob \"{g}\": {e}"))
}
