use ygg_domain::graph::Harness;

use super::DemoStep;

/// The demo: one Claude Code session of three turns, and a Cursor session forked from its second
/// turn.
pub const DEMO_STEPS: [DemoStep; 6] = [
    DemoStep::Open {
        session: 1,
        harness: Harness::ClaudeCode,
        forked_from: None,
    },
    DemoStep::Record {
        turn: 1,
        session: 1,
        prompt: "Sketch the graph view",
    },
    DemoStep::Record {
        turn: 2,
        session: 1,
        prompt: "Write it in Rust",
    },
    DemoStep::Record {
        turn: 3,
        session: 1,
        prompt: "Prove the core with Kani",
    },
    DemoStep::Open {
        session: 2,
        harness: Harness::Cursor,
        forked_from: Some((1, 2)),
    },
    DemoStep::Record {
        turn: 1,
        session: 2,
        prompt: "Try Creusot on the same core",
    },
];
