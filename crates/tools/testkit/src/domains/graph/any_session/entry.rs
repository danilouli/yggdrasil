use proptest::prelude::*;
use ygg_domain::graph::{AgentId, ProjectId, Session, SessionId};

use crate::domains::graph::{ID_RANGE, any_prompt_ref};

/// Any session to add, holding no prompt yet: id, agent and project from [`ID_RANGE`], forked
/// from any prompt reference or not forked.
pub fn any_session() -> impl Strategy<Value = Session> {
    let forked_from = prop::option::of(any_prompt_ref());
    (ID_RANGE, ID_RANGE, ID_RANGE, forked_from).prop_map(|(id, agent, project, forked_from)| {
        Session {
            id: SessionId(id),
            agent: AgentId(agent),
            project: ProjectId(project),
            forked_from,
            prompts: Vec::new(),
        }
    })
}
