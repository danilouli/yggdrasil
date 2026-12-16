use ygg_domain::graph::{GraphError, Mount, ProjectId, Session, SessionId, Turn, TurnId, TurnRef};
use ygg_local::workspace::LocalWorkspace;

use crate::domains::overview::DemoStep;

fn apply(workspace: &mut LocalWorkspace, step: DemoStep) -> Result<(), GraphError> {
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
                prompt: prompt.to_owned(),
                reply: String::new(),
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
pub fn seed_demo(steps: &[DemoStep]) -> Result<LocalWorkspace, GraphError> {
    let mut workspace = LocalWorkspace::default();
    for step in steps {
        apply(&mut workspace, *step)?;
    }
    Ok(workspace)
}
