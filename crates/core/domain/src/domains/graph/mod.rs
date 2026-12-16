//! The graph of agents' work: sessions are nodes, each holding its chain of prompts, linked by
//! forks and merges.

mod agent_type;
mod graph_error_type;
mod graph_store_type;
mod graph_type;
mod merge_type;
mod project_type;
mod prompt_ref_type;
mod prompt_type;
mod session_type;

pub use agent_type::AgentId;
pub use graph_error_type::GraphError;
pub use graph_store_type::GraphStore;
pub use graph_type::Graph;
pub use merge_type::Merge;
pub use project_type::ProjectId;
pub use prompt_ref_type::PromptRef;
pub use prompt_type::{Prompt, PromptId};
pub use session_type::{Session, SessionId};
