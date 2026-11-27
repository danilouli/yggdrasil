//! `ygg`: prints a demo agent graph, until the graph view exists.

mod domains {
    pub mod overview;
}

use domains::overview::{DEMO_STEPS, render_graph, seed_demo};
use ygg_domain::graph::GraphError;

fn main() -> Result<(), GraphError> {
    let workspace = seed_demo(&DEMO_STEPS)?;
    print!("{}", render_graph(&workspace.graph()));
    Ok(())
}
