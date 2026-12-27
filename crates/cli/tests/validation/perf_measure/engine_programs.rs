use super::engine_programs_of::engine_programs_of;

pub fn engine_programs() -> Vec<String> {
    engine_programs_of(&rules::Engine::ALL)
}
