use ygg_domain::graph::{
    Graph, Harness, Mount, Project, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId,
};
use ygg_domain::harness::{HarnessSession, HarnessTurn, SessionHandle};

use super::entry::ingest_session;

fn read(harness: Harness, project: &str, turns: &[(&str, &str)]) -> HarnessSession {
    let turns = turns.iter().map(|&(prompt, reply)| HarnessTurn {
        prompt: Prompt {
            content: prompt.to_owned(),
        },
        reply: Reply {
            content: reply.to_owned(),
        },
    });
    HarnessSession {
        handle: SessionHandle {
            harness,
            native_id: "native".to_owned(),
            project: project.into(),
        },
        turns: turns.collect(),
    }
}

fn turn(id: u64, prompt: &str, reply: &str) -> Turn {
    Turn {
        id: TurnId(id),
        prompt: Prompt {
            content: prompt.to_owned(),
        },
        reply: Reply {
            content: reply.to_owned(),
        },
        commit: None,
    }
}

fn project(id: u64, path: &str) -> Project {
    Project {
        id: ProjectId(id),
        path: path.into(),
    }
}

#[test]
#[ignore = "pending impl"]
fn ingests_into_an_empty_graph_from_id_one() {
    let mut graph = Graph::default();
    let turns = [("fix it", "fixed"), ("test it", "")];
    let id = ingest_session(&mut graph, read(Harness::Dsh, "/p/ygg", &turns));
    assert_eq!(id, SessionId(1));
    assert_eq!(graph.projects, [project(1, "/p/ygg")]);
    let expected = Session {
        id: SessionId(1),
        harness: Harness::Dsh,
        project: ProjectId(1),
        forked_from: None,
        mount: Mount::Mounted,
        turns: vec![turn(1, "fix it", "fixed"), turn(2, "test it", "")],
    };
    assert_eq!(graph.sessions, [expected]);
    assert!(graph.merges.is_empty());
}

#[test]
#[ignore = "pending impl"]
fn reuses_the_project_of_the_same_path() {
    let mut graph = Graph::default();
    ingest_session(&mut graph, read(Harness::ClaudeCode, "/p/ygg", &[]));
    let id = ingest_session(&mut graph, read(Harness::Dsh, "/p/ygg", &[]));
    assert_eq!(id, SessionId(2));
    assert_eq!(graph.projects, [project(1, "/p/ygg")]);
    assert_eq!(graph.sessions[1].project, ProjectId(1));
}

#[test]
#[ignore = "pending impl"]
fn creates_the_next_project_for_a_new_path() {
    let mut graph = Graph::default();
    ingest_session(&mut graph, read(Harness::ClaudeCode, "/p/ygg", &[]));
    let id = ingest_session(&mut graph, read(Harness::ClaudeCode, "/p/bloup", &[]));
    assert_eq!(id, SessionId(2));
    let expected = [project(1, "/p/ygg"), project(2, "/p/bloup")];
    assert_eq!(graph.projects, expected);
    assert_eq!(graph.sessions[1].project, ProjectId(2));
}

#[test]
#[ignore = "pending impl"]
fn allocates_past_the_highest_ids_held() {
    let mut graph = Graph::default();
    graph.projects.push(project(7, "/p/old"));
    ingest_session(&mut graph, read(Harness::ClaudeCode, "/p/old", &[]));
    graph.sessions[0].id = SessionId(4);
    let id = ingest_session(&mut graph, read(Harness::Dsh, "/p/new", &[]));
    assert_eq!(id, SessionId(5));
    let expected = [project(7, "/p/old"), project(8, "/p/new")];
    assert_eq!(graph.projects, expected);
    assert_eq!(graph.sessions[0].project, ProjectId(7));
}

#[test]
#[ignore = "pending impl"]
fn an_empty_session_holds_no_turn() {
    let mut graph = Graph::default();
    ingest_session(&mut graph, read(Harness::ClaudeCode, "/p/ygg", &[]));
    assert!(graph.sessions[0].turns.is_empty());
}
