use ygg_domain::graph::{
    Graph, Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId,
};

use super::entry::append_turn;

fn turn(id: u64) -> Turn {
    Turn {
        id: TurnId(id),
        prompt: Prompt::default(),
        reply: Reply::default(),
        commit: None,
    }
}

/// One session holding one turn of any id, any target session, and a turn of any id.
fn any_graph_session_and_turn() -> (Graph, SessionId, Turn) {
    let held = Session {
        id: SessionId(0),
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from: None,
        turns: vec![turn(kani::any())],
    };
    let graph = Graph {
        projects: Vec::new(),
        sessions: vec![held],
        merges: Vec::new(),
    };
    (graph, SessionId(kani::any()), turn(kani::any()))
}

/// See `accepted_turns_have_a_known_session_and_a_fresh_id` in properties.yml.
#[kani::proof]
#[kani::unwind(3)]
fn accepted_turns_have_a_known_session_and_a_fresh_id() {
    let (mut graph, session, appended) = any_graph_session_and_turn();
    let first = graph.sessions[0].turns[0].id;
    let id = appended.id;
    let accepted = append_turn(&mut graph, session, appended).is_ok();
    assert_eq!(accepted, session == SessionId(0) && id != first);
    let held = graph.sessions[0].turns.len();
    assert_eq!(held, if accepted { 2 } else { 1 });
    // Freeing the graph is most of the formula, and no part of the claim.
    std::mem::forget(graph);
}
