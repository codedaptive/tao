// codechi:test zut

use super::cctao_options;

#[test]
fn cctao_options_names_and_sets_the_module() {
    let (file, text) = cctao_options();
    assert!(file.ends_with(".markdownlint-cli2.cjs") && !file.contains('/'), "{file}");
    let settings = [
        "noInlineConfig: true",
        "fix: false",
        "noBanner: true",
        "noProgress: true",
        "outputFormatters: [[ (o) => { o.logMessage(JSON.stringify(o.results)); } ]]",
    ];
    for setting in settings {
        assert!(text.contains(setting), "{setting}");
    }
}
