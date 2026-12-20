use super::{one_glob, Scope};
use globset::{GlobSet, GlobSetBuilder};

impl Scope {
    pub fn build(paths: &[String], exclude: &[String], kit_paths: Option<&[String]>) -> Result<Scope, String> {
        Ok(Scope {
            include: if paths.is_empty() { None } else { Some(glob_set(paths)?) },
            exclude: glob_set(exclude)?,
            excludes_all: exclude.iter().any(|glob| {
                glob.strip_suffix("/*").unwrap_or(glob).split('/').all(|part| part == "**")
            }),
            kits: kit_paths.map(glob_set).transpose()?,
        })
    }
}

fn glob_set(globs: &[String]) -> Result<GlobSet, String> {
    let mut set = GlobSetBuilder::new();
    for g in globs {
        set.add(one_glob(g)?);
    }
    set.build().map_err(|e| format!("bad glob set: {e}"))
}
