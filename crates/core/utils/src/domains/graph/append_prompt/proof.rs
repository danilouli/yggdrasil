use ygg_domain::graph::{AgentId, Graph, ProjectId, Prompt, PromptId, Session, SessionId};

use super::entry::append_prompt;

fn session(id: u64) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: None,
    }
}

/// One session holding one prompt of any id, and any prompt to append.
fn any_graph_and_prompt() -> (Graph, Prompt) {
    let mut graph = Graph::default();
    graph.sessions.push(session(0));
    graph.prompts.push(Prompt {
        id: PromptId(kani::any()),
        session: SessionId(0),
        text: String::new(),
    });
    let appended = Prompt {
        id: PromptId(kani::any()),
        session: SessionId(kani::any()),
        text: String::new(),
    };
    (graph, appended)
}

/// See `accepted_prompts_have_a_known_session_and_a_fresh_id` in properties.yml.
#[kani::proof]
#[kani::unwind(3)]
fn accepted_prompts_have_a_known_session_and_a_fresh_id() {
    let (mut graph, appended) = any_graph_and_prompt();
    let first = graph.prompts[0].id;
    let accepted = append_prompt(&mut graph, appended.clone()).is_ok();
    assert_eq!(
        accepted,
        appended.session == SessionId(0) && appended.id != first
    );
    assert_eq!(graph.prompts.len(), if accepted { 2 } else { 1 });
}
