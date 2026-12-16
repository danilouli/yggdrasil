use ygg_domain::graph::TurnRef;

use crate::domains::graph::{GraphStep, sample};

use super::entry::any_graph_steps;

#[test]
fn gives_up_to_twelve_steps_of_both_kinds() {
    let runs = sample(&any_graph_steps(), 100);
    assert!(runs.iter().all(|steps| steps.len() <= 12));
    let steps: Vec<&GraphStep> = runs.iter().flatten().collect();
    let sessions = steps
        .iter()
        .filter(|step| matches!(step, GraphStep::AddSession(_)));
    let turns = steps
        .iter()
        .filter(|step| matches!(step, GraphStep::AppendTurn(..)));
    assert!(sessions.count() > 0 && turns.count() > 0);
}

/// Whether some fork in `steps` names a turn an earlier step sent.
fn forks_from_a_sent_turn(steps: &[GraphStep]) -> bool {
    let mut sent: Vec<TurnRef> = Vec::new();
    for step in steps {
        match step {
            GraphStep::AppendTurn(session, turn) => sent.push(TurnRef {
                session: *session,
                turn: turn.id,
            }),
            GraphStep::AddSession(session) => {
                if session
                    .forked_from
                    .is_some_and(|point| sent.contains(&point))
                {
                    return true;
                }
            }
        }
    }
    false
}

#[test]
fn often_forks_from_a_turn_an_earlier_step_sent() {
    let runs = sample(&any_graph_steps(), 200);
    let aimed = runs.iter().filter(|steps| forks_from_a_sent_turn(steps));
    assert!(aimed.count() >= 50);
}
