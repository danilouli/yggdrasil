use ygg_domain::graph::Harness;

/// One step of a scripted workspace history, as plain literal data.
#[derive(Clone, Copy, Debug)]
pub enum DemoStep {
    /// Open session `session` in `harness`, as a fork of `(session, turn)` when set.
    Open {
        session: u64,
        harness: Harness,
        forked_from: Option<(u64, u64)>,
    },
    /// Record turn `turn`, prompted with `prompt`, at the end of `session`.
    Record {
        turn: u64,
        session: u64,
        prompt: &'static str,
    },
}
