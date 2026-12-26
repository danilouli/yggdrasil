use ygg_domain::graph::{
    GraphError, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId, TurnRef,
};
use ygg_headless::workspace::Workspace;

use crate::domains::overview::DemoStep;

fn apply(workspace: &mut Workspace, step: DemoStep) -> Result<(), GraphError> {
    match step {
        DemoStep::Open {
            session,
            harness,
            forked_from,
        } => workspace.open_session(Session {
            id: SessionId(session),
            harness,
            mount: Mount::Mounted,
            project: ProjectId(1),
            forked_from: forked_from.map(|(session, turn)| TurnRef {
                session: SessionId(session),
                turn: TurnId(turn),
            }),
            turns: Vec::new(),
        }),
        DemoStep::Record {
            turn,
            session,
            prompt,
        } => workspace.record_turn(
            SessionId(session),
            Turn {
                id: TurnId(turn),
                prompt: Prompt {
                    content: prompt.to_owned(),
                },
                reply: Reply::default(),
                commit: None,
            },
        ),
    }
}

/// A fresh workspace with `steps` replayed into it, in order.
///
/// # Errors
///
/// The first step the graph refuses.
pub fn seed_demo(steps: &[DemoStep]) -> Result<Workspace, GraphError> {
    let mut workspace = Workspace::default();
    for step in steps {
        apply(&mut workspace, *step)?;
    }
    Ok(workspace)
}
