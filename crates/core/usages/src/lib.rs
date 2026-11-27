//! Business flows: they load through injected ports, apply core rules, and save.

mod domains {
    pub mod recording;
}

pub use domains::recording;
