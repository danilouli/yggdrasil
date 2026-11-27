mod entry;
#[cfg(kani)]
mod proof;
#[cfg(test)]
mod unit_test;

pub use entry::append_prompt;
