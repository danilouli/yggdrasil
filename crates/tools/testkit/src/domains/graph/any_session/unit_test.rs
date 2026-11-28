use crate::domains::graph::{ID_RANGE, sample};

use super::entry::any_session;

#[test]
fn draws_every_id_from_the_range() {
    for session in sample(&any_session(), 200) {
        assert!(ID_RANGE.contains(&session.id.0));
        assert!(ID_RANGE.contains(&session.agent.0));
        assert!(ID_RANGE.contains(&session.project.0));
        assert!(
            session
                .forked_from
                .is_none_or(|from| ID_RANGE.contains(&from.0))
        );
    }
}

#[test]
fn gives_both_forks_and_new_sessions() {
    let sessions = sample(&any_session(), 200);
    assert!(sessions.iter().any(|session| session.forked_from.is_some()));
    assert!(sessions.iter().any(|session| session.forked_from.is_none()));
}
