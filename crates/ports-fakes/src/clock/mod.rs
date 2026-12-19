mod clock_contract;
mod fake_clock;
mod fake_clock_clock;
mod fake_clock_new;

pub use clock_contract::clock_contract;
pub use fake_clock::FakeClock;

#[cfg(test)]
mod clock_contract_tests;
