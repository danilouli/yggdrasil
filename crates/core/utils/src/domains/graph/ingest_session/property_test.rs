use std::collections::BTreeSet;
use std::path::PathBuf;

use proptest::prelude::*;
use ygg_domain::graph::{Graph, Harness, Prompt, Reply};
use ygg_domain::harness::{HarnessSession, HarnessTurn, SessionHandle};

use super::entry::ingest_session;

fn any_turn() -> impl Strategy<Value = HarnessTurn> {
    ("[a-z]{0,3}", "[a-z]{0,3}").prop_map(|(prompt, reply)| HarnessTurn {
        prompt: Prompt { content: prompt },
        reply: Reply { content: reply },
    })
}

/// A session read from either harness, in one of three project folders so paths repeat.
fn any_read() -> impl Strategy<Value = HarnessSession> {
    let harness = prop_oneof![Just(Harness::ClaudeCode), Just(Harness::Dsh)];
    let turns = prop::collection::vec(any_turn(), 0..4);
    (harness, 0..3_u8, turns).prop_map(|(harness, project, turns)| HarnessSession {
        handle: SessionHandle {
            harness,
            native_id: "native".to_owned(),
            project: PathBuf::from(format!("/p/{project}")),
        },
        turns,
    })
}

fn any_reads() -> impl Strategy<Value = Vec<HarnessSession>> {
    prop::collection::vec(any_read(), 0..6)
}

proptest! {
    #[test]
    #[ignore = "pending impl"]
    fn ingested_sessions_keep_unique_ids_and_projects(reads in any_reads()) {
        let mut graph = Graph::default();
        let ids: Vec<_> = reads.iter().map(|read| ingest_session(&mut graph, read.clone())).collect();
        prop_assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), reads.len());
        prop_assert_eq!(graph.sessions.len(), reads.len());
        let project_ids: BTreeSet<_> = graph.projects.iter().map(|project| project.id).collect();
        prop_assert_eq!(project_ids.len(), graph.projects.len());
        let paths: BTreeSet<_> = graph.projects.iter().map(|project| &project.path).collect();
        let read_paths: BTreeSet<_> = reads.iter().map(|read| &read.handle.project).collect();
        prop_assert_eq!(paths.len(), graph.projects.len());
        prop_assert_eq!(paths, read_paths);
        for (read, id) in reads.iter().zip(ids) {
            let session = graph.sessions.iter().find(|session| session.id == id).unwrap();
            let project = graph.projects.iter().find(|project| project.id == session.project);
            prop_assert_eq!(project.map(|project| &project.path), Some(&read.handle.project));
            prop_assert_eq!(session.turns.len(), read.turns.len());
        }
    }
}
