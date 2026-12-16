use ygg_domain::graph::{AgentId, Graph, ProjectId, Prompt, PromptId, Session, SessionId};

use super::entry::append_prompt;

fn prompt(id: u64) -> Prompt {
    Prompt {
        id: PromptId(id),
        text: String::new(),
    }
}

/// One session holding one prompt of any id, any target session, and a prompt of any id.
fn any_graph_session_and_prompt() -> (Graph, SessionId, Prompt) {
    let held = Session {
        id: SessionId(0),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: None,
        prompts: vec![prompt(kani::any())],
    };
    let graph = Graph {
        sessions: vec![held],
        merges: Vec::new(),
    };
    (graph, SessionId(kani::any()), prompt(kani::any()))
}

/// See `accepted_prompts_have_a_known_session_and_a_fresh_id` in properties.yml.
#[kani::proof]
#[kani::unwind(3)]
fn accepted_prompts_have_a_known_session_and_a_fresh_id() {
    let (mut graph, session, appended) = any_graph_session_and_prompt();
    let first = graph.sessions[0].prompts[0].id;
    let accepted = append_prompt(&mut graph, session, appended.clone()).is_ok();
    assert_eq!(accepted, session == SessionId(0) && appended.id != first);
    let held = graph.sessions[0].prompts.len();
    assert_eq!(held, if accepted { 2 } else { 1 });
}
