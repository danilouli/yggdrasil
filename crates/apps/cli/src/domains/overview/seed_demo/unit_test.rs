use ygg_domain::graph::{GraphError, SessionId};

use super::entry::seed_demo;
use crate::domains::overview::{DEMO_STEPS, DemoStep};

#[test]
fn replays_the_demo_into_two_sessions_and_four_prompts() {
    let graph = seed_demo(&DEMO_STEPS).unwrap().graph();
    assert_eq!(graph.sessions.len(), 2);
    assert_eq!(graph.prompts.len(), 4);
    assert_eq!(graph.edges.len(), 3);
}

#[test]
fn stops_at_the_first_refused_step() {
    let steps = [DemoStep::Record {
        prompt: 1,
        session: 9,
        text: "orphan",
    }];
    let refused = seed_demo(&steps).err();
    assert_eq!(refused, Some(GraphError::UnknownSession(SessionId(9))));
}
