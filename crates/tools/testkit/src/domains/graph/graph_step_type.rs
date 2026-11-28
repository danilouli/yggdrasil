use ygg_domain::graph::{Prompt, Session};

/// One change to a graph, as data. A property applies it with the function under test, so the
/// generator never relies on the code it helps test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphStep {
    AddSession(Session),
    AppendPrompt(Prompt),
}
