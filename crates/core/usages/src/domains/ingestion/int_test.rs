use ygg_domain::graph::{Graph, GraphStore, Harness, ProjectId, Prompt, Reply, SessionId};
use ygg_domain::harness::{
    DiscoveredSessions, HarnessReader, HarnessReaderError, HarnessReaderWarning, HarnessSession,
    HarnessTurn, SessionHandle,
};
use ygg_utils::harness::HarnessReaders;

use super::{discover_sessions, import_session};

#[derive(Default)]
struct FakeStore(Graph);

impl GraphStore for FakeStore {
    fn load(&self) -> Graph {
        self.0.clone()
    }
    fn save(&mut self, graph: Graph) {
        self.0 = graph;
    }
}

/// A harness holding one session, and one file it could not scan.
struct FakeReader {
    session: HarnessSession,
    warning: HarnessReaderWarning,
}

impl HarnessReader for FakeReader {
    fn harness(&self) -> Harness {
        self.session.handle.harness
    }
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        Ok(DiscoveredSessions {
            sessions: vec![self.session.handle.clone()],
            warnings: vec![self.warning.clone()],
        })
    }
    fn read_session(&self, handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError> {
        assert_eq!(handle, &self.session.handle);
        Ok(self.session.clone())
    }
}

fn reader(harness: Harness, native_id: &str, prompt: &str) -> FakeReader {
    let turn = HarnessTurn {
        prompt: Prompt {
            content: prompt.to_owned(),
        },
        reply: Reply {
            content: format!("{prompt}: done"),
        },
    };
    let handle = SessionHandle {
        harness,
        native_id: native_id.to_owned(),
        project: "/p/ygg".into(),
    };
    let warning = HarnessReaderWarning {
        harness,
        path: format!("/scan/{native_id}.broken").into(),
        detail: "corrupt header".to_owned(),
    };
    let session = HarnessSession {
        handle,
        turns: vec![turn],
    };
    FakeReader { session, warning }
}

#[test]
#[ignore = "pending impl"]
fn discover_and_import_across_two_harnesses() {
    let mut readers = HarnessReaders::default();
    let claude = reader(Harness::ClaudeCode, "c1", "fix the build");
    let dsh = reader(Harness::Dsh, "d1", "write the docs");
    let expected = DiscoveredSessions {
        sessions: vec![claude.session.handle.clone(), dsh.session.handle.clone()],
        warnings: vec![claude.warning.clone(), dsh.warning.clone()],
    };
    readers.register(claude).unwrap();
    readers.register(dsh).unwrap();
    let discovered = discover_sessions(&readers).unwrap();
    assert_eq!(discovered, expected);
    let mut store = FakeStore::default();
    let ids: Vec<_> = discovered
        .sessions
        .iter()
        .map(|handle| import_session(&mut store, &readers, handle).unwrap())
        .collect();
    assert_eq!(ids, [SessionId(1), SessionId(2)]);
    let graph = store.load();
    assert_eq!(graph.projects.len(), 1);
    let sessions = graph.sessions.iter();
    let held: Vec<_> = sessions
        .map(|s| (s.harness, s.project, s.turns[0].prompt.content.as_str()))
        .collect();
    let expected = [
        (Harness::ClaudeCode, ProjectId(1), "fix the build"),
        (Harness::Dsh, ProjectId(1), "write the docs"),
    ];
    assert_eq!(held, expected);
}
