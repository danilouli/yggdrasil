use super::DemoStep;

/// The demo: one session of three prompts, and a second agent's fork of its second prompt.
pub const DEMO_STEPS: [DemoStep; 6] = [
    DemoStep::Open {
        session: 1,
        agent: 1,
        forked_from: None,
    },
    DemoStep::Record {
        prompt: 1,
        session: 1,
        text: "Sketch the graph view",
    },
    DemoStep::Record {
        prompt: 2,
        session: 1,
        text: "Write it in Rust",
    },
    DemoStep::Record {
        prompt: 3,
        session: 1,
        text: "Prove the core with Kani",
    },
    DemoStep::Open {
        session: 2,
        agent: 2,
        forked_from: Some((1, 2)),
    },
    DemoStep::Record {
        prompt: 1,
        session: 2,
        text: "Try Creusot on the same core",
    },
];
