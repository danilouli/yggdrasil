use ygg_domain::graph::{
    AgentId, GraphError, ProjectId, Prompt, PromptId, PromptRef, Session, SessionId,
};
use ygg_local::workspace::LocalWorkspace;

use crate::domains::overview::DemoStep;

fn apply(workspace: &mut LocalWorkspace, step: DemoStep) -> Result<(), GraphError> {
    match step {
        DemoStep::Open {
            session,
            agent,
            forked_from,
        } => workspace.open_session(Session {
            id: SessionId(session),
            agent: AgentId(agent),
            project: ProjectId(1),
            forked_from: forked_from.map(|(session, prompt)| PromptRef {
                session: SessionId(session),
                prompt: PromptId(prompt),
            }),
            prompts: Vec::new(),
        }),
        DemoStep::Record {
            prompt,
            session,
            text,
        } => workspace.record_prompt(
            SessionId(session),
            Prompt {
                id: PromptId(prompt),
                text: text.to_owned(),
            },
        ),
    }
}

/// A fresh workspace with `steps` replayed into it, in order.
///
/// # Errors
///
/// The first step the graph refuses.
pub fn seed_demo(steps: &[DemoStep]) -> Result<LocalWorkspace, GraphError> {
    let mut workspace = LocalWorkspace::default();
    for step in steps {
        apply(&mut workspace, *step)?;
    }
    Ok(workspace)
}
