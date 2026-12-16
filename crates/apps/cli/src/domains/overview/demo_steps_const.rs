use super::DemoStep;

/// The demo: one session of three turns, and a second agent's fork of its second turn.
pub const DEMO_STEPS: [DemoStep; 6] = [
    DemoStep::Open {
        session: 1,
        agent: 1,
        forked_from: None,
    },
    DemoStep::Record {
        turn: 1,
        session: 1,
        text: "Sketch the graph view",
    },
    DemoStep::Record {
        turn: 2,
        session: 1,
        text: "Write it in Rust",
    },
    DemoStep::Record {
        turn: 3,
        session: 1,
        text: "Prove the core with Kani",
    },
    DemoStep::Open {
        session: 2,
        agent: 2,
        forked_from: Some((1, 2)),
    },
    DemoStep::Record {
        turn: 1,
        session: 2,
        text: "Try Creusot on the same core",
    },
];
