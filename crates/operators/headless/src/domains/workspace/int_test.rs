use ygg_domain::graph::{
    Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId, TurnRef,
};
use ygg_domain::harness::{
    DiscoveredSessions, HarnessReader, HarnessReaderError, HarnessSession, HarnessTurn,
    SessionHandle,
};
use ygg_utils::harness::HarnessReaders;

use super::Workspace;

/// A harness holding one session of two turns, named after the harness.
struct FakeReader(Harness);

impl HarnessReader for FakeReader {
    fn harness(&self) -> Harness {
        self.0
    }
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        let sessions = vec![SessionHandle {
            harness: self.0,
            native_id: format!("{:?}", self.0),
            project: "/p/ygg".into(),
        }];
        let warnings = Vec::new();
        Ok(DiscoveredSessions { sessions, warnings })
    }
    fn read_session(&self, handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError> {
        let turn = |text: &str| HarnessTurn {
            prompt: Prompt {
                content: format!("{} {text}", handle.native_id),
            },
            reply: Reply::default(),
        };
        let turns = vec![turn("first"), turn("second")];
        let handle = handle.clone();
        Ok(HarnessSession { handle, turns })
    }
}

fn session(id: u64, harness: Harness, forked_from: Option<TurnRef>) -> Session {
    Session {
        id: SessionId(id),
        harness,
        project: ProjectId(1),
        forked_from,
        mount: Mount::Mounted,
        turns: Vec::new(),
    }
}

fn turn(id: u64) -> Turn {
    Turn {
        id: TurnId(id),
        prompt: Prompt::default(),
        reply: Reply::default(),
        commit: None,
    }
}

#[test]
fn a_claude_code_session_is_forked_into_dsh() {
    let fork_point = TurnRef {
        session: SessionId(1),
        turn: TurnId(1),
    };
    let mut workspace = Workspace::default();
    workspace
        .open_session(session(1, Harness::ClaudeCode, None))
        .unwrap();
    workspace.record_turn(SessionId(1), turn(1)).unwrap();
    let fork = session(2, Harness::Dsh, Some(fork_point));
    workspace.open_session(fork).unwrap();
    workspace.record_turn(SessionId(2), turn(1)).unwrap();
    let graph = workspace.graph();
    let forks: Vec<_> = graph
        .sessions
        .iter()
        .map(|s| (s.harness, s.forked_from))
        .collect();
    let expected = [
        (Harness::ClaudeCode, None),
        (Harness::Dsh, Some(fork_point)),
    ];
    assert_eq!(forks, expected);
}

fn prompts(session: &Session) -> Vec<&str> {
    let turns = session.turns.iter();
    turns.map(|turn| turn.prompt.content.as_str()).collect()
}

#[test]
#[ignore = "pending impl"]
fn workspace_discovers_and_imports_from_injected_readers() {
    let mut readers = HarnessReaders::default();
    readers.register(FakeReader(Harness::ClaudeCode)).unwrap();
    readers.register(FakeReader(Harness::Dsh)).unwrap();
    let mut workspace = Workspace::with_readers(readers);
    let discovered = workspace.discover_sessions().unwrap();
    let handles = discovered.sessions.iter();
    let ids: Vec<&str> = handles.map(|h| h.native_id.as_str()).collect();
    assert_eq!(ids, ["ClaudeCode", "Dsh"]);
    for handle in &discovered.sessions {
        workspace.import_session(handle).unwrap();
    }
    let graph = workspace.graph();
    let prompts: Vec<Vec<&str>> = graph.sessions.iter().map(prompts).collect();
    let expected = [
        ["ClaudeCode first", "ClaudeCode second"],
        ["Dsh first", "Dsh second"],
    ];
    assert_eq!(prompts, expected);
}
