use super::Graph;

/// Port: where the graph is kept. Usages receive it; injectables implement it.
pub trait GraphStore {
    /// Returns the stored graph.
    fn load(&self) -> Graph;
    /// Replaces the stored graph.
    fn save(&mut self, graph: Graph);
}
