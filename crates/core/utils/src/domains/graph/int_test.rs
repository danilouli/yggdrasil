use ygg_domain::graph::{
    AgentId, Graph, GraphError, Merge, ProjectId, Prompt, PromptId, Session, SessionId,
};

use super::{add_session, append_prompt, transcript, unseen_prompts};

fn session(id: u64, forked_from: Option<u64>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(id),
        project: ProjectId(1),
        forked_from: forked_from.map(PromptId),
    }
}

fn prompt(id: u64, session: u64) -> Prompt {
    Prompt {
        id: PromptId(id),
        session: SessionId(session),
        text: format!("prompt {id}"),
    }
}

fn ids(ids: &[u64]) -> Vec<PromptId> {
    ids.iter().copied().map(PromptId).collect()
}

/// Main session 1 sends 1 and 2, session 2 forks at 1 and sends 3 and 4.
fn main_and_fork() -> Graph {
    let mut graph = Graph::default();
    add_session(&mut graph, session(1, None)).unwrap();
    append_prompt(&mut graph, prompt(1, 1)).unwrap();
    append_prompt(&mut graph, prompt(2, 1)).unwrap();
    add_session(&mut graph, session(2, Some(1))).unwrap();
    append_prompt(&mut graph, prompt(3, 2)).unwrap();
    append_prompt(&mut graph, prompt(4, 2)).unwrap();
    graph
}

#[test]
fn a_fork_continues_from_its_fork_point() {
    let graph = main_and_fork();
    assert_eq!(transcript(&graph, SessionId(2), None), ids(&[1, 3, 4]));
}

#[test]
fn a_fork_of_an_unknown_prompt_is_refused() {
    let mut graph = Graph::default();
    add_session(&mut graph, session(1, None)).unwrap();
    let before = graph.clone();
    let result = add_session(&mut graph, session(2, Some(9)));
    assert_eq!(result, Err(GraphError::UnknownPrompt(PromptId(9))));
    assert_eq!(graph, before);
}

#[test]
fn merging_a_fork_back_twice_injects_only_what_is_new() {
    let (fork, main) = (SessionId(2), SessionId(1));
    let mut graph = main_and_fork();
    assert_eq!(unseen_prompts(&graph, fork, main), Ok(ids(&[3, 4])));
    append_prompt(&mut graph, prompt(5, 1)).unwrap();
    let first = Merge {
        from: fork,
        up_to: PromptId(4),
        into: PromptId(5),
    };
    graph.merges.push(first);
    append_prompt(&mut graph, prompt(6, 2)).unwrap();
    assert_eq!(unseen_prompts(&graph, fork, main), Ok(ids(&[6])));
}
