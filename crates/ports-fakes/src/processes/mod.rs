mod fake_processes;
mod fake_processes_new;
mod fake_processes_processes;
mod fake_processes_with_file;
mod fake_processes_with_program;
mod fake_processes_with_unreadable;
mod processes_contract;
mod processes_contract_separator_rows;
mod processes_scenario;
mod without_dot_dot;

#[cfg(test)]
mod without_dot_dot_tests;

pub use fake_processes::FakeProcesses;
pub use processes_contract::processes_contract;
pub use processes_scenario::ProcessesScenario;

#[cfg(test)]
mod processes_contract_tests;
