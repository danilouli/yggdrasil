use proptest::prelude::*;
use ygg_domain::graph::{AgentId, ProjectId, PromptId, Session, SessionId};

use crate::domains::graph::ID_RANGE;

/// Any session: id, agent and project from [`ID_RANGE`], forked from a prompt id of that range or
/// not forked.
pub fn any_session() -> impl Strategy<Value = Session> {
    let forked_from = prop::option::of(ID_RANGE);
    (ID_RANGE, ID_RANGE, ID_RANGE, forked_from).prop_map(|(id, agent, project, forked_from)| {
        Session {
            id: SessionId(id),
            agent: AgentId(agent),
            project: ProjectId(project),
            forked_from: forked_from.map(PromptId),
        }
    })
}
