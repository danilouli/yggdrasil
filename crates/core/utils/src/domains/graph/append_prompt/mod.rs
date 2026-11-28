mod entry;
#[cfg(kani)]
mod proof;
#[cfg(test)]
mod property_test;
#[cfg(test)]
mod unit_test;

pub use entry::append_prompt;
