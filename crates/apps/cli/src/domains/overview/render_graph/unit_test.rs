use ygg_domain::graph::{
    Graph, Harness, Merge, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId,
    TurnRef,
};

use super::entry::render_graph;

fn at(session: u64, turn: u64) -> TurnRef {
    TurnRef {
        session: SessionId(session),
        turn: TurnId(turn),
    }
}

fn session(id: u64, forked_from: Option<TurnRef>, turns: &[(u64, &str)]) -> Session {
    Session {
        id: SessionId(id),
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from,
        turns: turns
            .iter()
            .map(|&(id, text)| Turn {
                id: TurnId(id),
                prompt: Prompt {
                    content: text.to_owned(),
                },
                reply: Reply::default(),
                commit: None,
            })
            .collect(),
    }
}

/// A Claude Code session and its fork into dsh.
fn fork_graph() -> Graph {
    let mut fork = session(2, Some(at(1, 1)), &[(1, "fork")]);
    fork.harness = Harness::Dsh;
    Graph {
        projects: Vec::new(),
        sessions: vec![session(1, None, &[(1, "hi"), (2, "go")]), fork],
        merges: Vec::new(),
    }
}

#[test]
fn renders_sessions_with_their_turns_and_fork_points() {
    let expected = "session 1 (Claude Code)\n  #1 hi\n  #2 go\n\
                    session 2 (dsh, forked from session 1 #1)\n  #1 fork\n";
    assert_eq!(render_graph(&fork_graph()), expected);
}

#[test]
fn renders_merges_after_the_sessions() {
    let mut graph = fork_graph();
    graph.sessions[0].turns.push(Turn {
        id: TurnId(3),
        prompt: Prompt {
            content: "merged".to_owned(),
        },
        reply: Reply::default(),
        commit: None,
    });
    graph.merges.push(Merge {
        from: at(2, 1),
        into: at(1, 3),
    });
    let text = render_graph(&graph);
    let merges = "\nmerges\n  session 2 #1 => session 1 #3\n";
    assert!(text.ends_with(merges), "{text}");
}

#[test]
fn marks_unmounted_sessions() {
    let mut graph = fork_graph();
    graph.sessions[0].mount = Mount::Unmounted;
    let text = render_graph(&graph);
    assert!(
        text.starts_with("session 1 (Claude Code, unmounted)\n"),
        "{text}"
    );
}
