pub fn engine_programs_of(engines: &[rules::Engine]) -> Vec<String> {
    let mut programs = Vec::new();
    for &engine in engines {
        let program = engines::entry_of(engine).program;
        if program != "git" && !programs.iter().any(|p| p == program) {
            programs.push(program.to_owned());
        }
    }
    programs
}
