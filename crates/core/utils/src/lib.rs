//! Pure business rules over the domain: values in, values out. No I/O.

mod domains {
    pub mod graph;
}

pub use domains::graph;
