use ygg_domain::graph::{Harness, Mount};

use crate::domains::graph::{ID_RANGE, sample};

use super::entry::any_session;

#[test]
fn draws_ids_from_the_range_and_holds_no_turn() {
    for session in sample(&any_session(), 200) {
        assert!(ID_RANGE.contains(&session.id.0));
        assert!(ID_RANGE.contains(&session.project.0));
        assert_eq!(session.turns.len(), 0);
    }
}

#[test]
fn gives_both_forks_and_new_sessions() {
    let sessions = sample(&any_session(), 200);
    assert!(sessions.iter().any(|session| session.forked_from.is_some()));
    assert!(sessions.iter().any(|session| session.forked_from.is_none()));
}

#[test]
fn gives_every_harness_and_mount_state() {
    let sessions = sample(&any_session(), 200);
    for harness in [Harness::ClaudeCode, Harness::Cursor] {
        assert!(sessions.iter().any(|session| session.harness == harness));
    }
    for mount in [Mount::Mounted, Mount::Unmounted] {
        assert!(sessions.iter().any(|session| session.mount == mount));
    }
}
