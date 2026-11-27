//! Implementations of domain ports that hold no secret.

mod domains {
    pub mod store;
}

pub use domains::store;
