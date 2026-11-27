//! The graph of agents' work: prompts are nodes, sessions group them, edges link them.

mod agent_type;
mod edge_type;
mod graph_error_type;
mod graph_store_type;
mod graph_type;
mod project_type;
mod prompt_type;
mod session_type;

pub use agent_type::AgentId;
pub use edge_type::Edge;
pub use graph_error_type::GraphError;
pub use graph_store_type::GraphStore;
pub use graph_type::Graph;
pub use project_type::ProjectId;
pub use prompt_type::{Prompt, PromptId};
pub use session_type::{Session, SessionId};
