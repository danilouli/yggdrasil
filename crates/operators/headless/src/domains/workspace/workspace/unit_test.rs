use ygg_domain::graph::{
    Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId,
};
use ygg_domain::harness::{
    DiscoveredSessions, HarnessReader, HarnessReaderError, HarnessSession, HarnessTurn,
    SessionHandle,
};
use ygg_utils::harness::HarnessReaders;

use super::entry::Workspace;

/// A Claude Code harness holding one session of one turn.
struct OneSessionReader;

fn handle() -> SessionHandle {
    SessionHandle {
        harness: Harness::ClaudeCode,
        native_id: "abc".to_owned(),
        project: "/p/ygg".into(),
    }
}

impl HarnessReader for OneSessionReader {
    fn harness(&self) -> Harness {
        Harness::ClaudeCode
    }
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        Ok(DiscoveredSessions {
            sessions: vec![handle()],
            warnings: Vec::new(),
        })
    }
    fn read_session(&self, _handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError> {
        let turn = HarnessTurn {
            prompt: Prompt {
                content: "fix it".to_owned(),
            },
            reply: Reply::default(),
        };
        Ok(HarnessSession {
            handle: handle(),
            turns: vec![turn],
        })
    }
}

fn workspace_with_reader() -> Workspace {
    let mut readers = HarnessReaders::default();
    readers.register(OneSessionReader).unwrap();
    Workspace::with_readers(readers)
}

#[test]
fn records_a_session_of_two_turns() {
    let mut workspace = Workspace::default();
    workspace
        .open_session(Session {
            id: SessionId(1),
            harness: Harness::ClaudeCode,
            mount: Mount::Mounted,
            project: ProjectId(1),
            forked_from: None,
            turns: Vec::new(),
        })
        .unwrap();
    let turns = [1, 2].map(|id| Turn {
        id: TurnId(id),
        prompt: Prompt::default(),
        reply: Reply::default(),
        commit: None,
    });
    for turn in turns.clone() {
        workspace.record_turn(SessionId(1), turn).unwrap();
    }
    assert_eq!(workspace.graph().sessions[0].turns, turns);
}

#[test]
#[ignore = "pending impl"]
fn a_default_workspace_discovers_nothing_yet() {
    let workspace = Workspace::default();
    let discovered = workspace.discover_sessions();
    assert_eq!(discovered, Ok(DiscoveredSessions::default()));
}

#[test]
#[ignore = "pending impl"]
fn discovers_through_its_readers() {
    let discovered = workspace_with_reader().discover_sessions().unwrap();
    assert_eq!(discovered.sessions, [handle()]);
}

#[test]
#[ignore = "pending impl"]
fn imports_a_session_into_its_graph() {
    let mut workspace = workspace_with_reader();
    assert_eq!(workspace.import_session(&handle()), Ok(SessionId(1)));
    let graph = workspace.graph();
    assert_eq!(graph.projects[0].path, handle().project);
    assert_eq!(graph.sessions[0].turns[0].prompt.content, "fix it");
}

#[test]
#[ignore = "pending impl"]
fn refuses_to_import_from_a_harness_it_cannot_read() {
    let mut workspace = workspace_with_reader();
    let dsh = SessionHandle {
        harness: Harness::Dsh,
        ..handle()
    };
    let result = workspace.import_session(&dsh);
    assert_eq!(result, Err(HarnessReaderError::NoReader(Harness::Dsh)));
    assert!(workspace.graph().sessions.is_empty());
}
