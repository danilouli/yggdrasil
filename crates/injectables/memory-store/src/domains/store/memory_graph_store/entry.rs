use ygg_domain::graph::{Graph, GraphStore};

/// Keeps the graph in memory: for tests and the first local runs.
#[derive(Debug, Default)]
pub struct MemoryGraphStore {
    graph: Graph,
}

impl GraphStore for MemoryGraphStore {
    fn load(&self) -> Graph {
        self.graph.clone()
    }

    fn save(&mut self, graph: Graph) {
        self.graph = graph;
    }
}
