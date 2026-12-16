use proptest::prelude::*;
use ygg_domain::graph::{Harness, Mount, ProjectId, Session, SessionId};

use crate::domains::graph::{ID_RANGE, any_turn_ref};

fn any_harness() -> impl Strategy<Value = Harness> {
    prop_oneof![Just(Harness::ClaudeCode), Just(Harness::Cursor)]
}

fn any_mount() -> impl Strategy<Value = Mount> {
    prop_oneof![Just(Mount::Mounted), Just(Mount::Unmounted)]
}

/// Any session to add, holding no turn yet: id and project from [`ID_RANGE`], any harness and
/// mount state, forked from any turn reference or not forked.
pub fn any_session() -> impl Strategy<Value = Session> {
    let forked_from = prop::option::of(any_turn_ref());
    let parts = (ID_RANGE, any_harness(), ID_RANGE, forked_from, any_mount());
    parts.prop_map(|(id, harness, project, forked_from, mount)| Session {
        id: SessionId(id),
        harness,
        project: ProjectId(project),
        forked_from,
        mount,
        turns: Vec::new(),
    })
}
