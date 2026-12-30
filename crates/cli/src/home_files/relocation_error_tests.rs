// codechi:test zut
use super::relocation_error::relocation_error;
use ccutillib::config_file::Error;
use std::{io, path::Path};

#[test]
fn relocation_errors_distinguish_an_occupied_target_from_an_installed_copy() {
    let source = Path::new("home/alias/.config/cctao/config.toml");
    let target = Path::new("home/alias/.code-chi/cctao.toml");
    let cases: &[(Error, &[&str], &str)] = &[
        (Error::Conflict, &["home/alias/.config/cctao/config.toml", "home/alias/.code-chi/cctao.toml", "occupied"], "compare"),
        (
            Error::SourceRetained(io::Error::other("cannot unlink")),
            &["home/alias/.code-chi/cctao.toml is active", "home/alias/.config/cctao/config.toml remains", "cannot unlink"],
            "by hand",
        ),
    ];
    for (error, facts, fix) in cases {
        let failure = relocation_error(source, target, error);
        for fact in *facts {
            assert!(failure.what.contains(*fact), "{error}: {failure:?}");
        }
        assert!(failure.fix.to_lowercase().contains(*fix), "{error}: {failure:?}");
    }
}
