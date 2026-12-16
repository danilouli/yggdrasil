/// One step of a scripted workspace history, as plain literal data.
#[derive(Clone, Copy, Debug)]
pub enum DemoStep {
    /// Open session `session` for `agent`, as a fork of `(session, prompt)` when set.
    Open {
        session: u64,
        agent: u64,
        forked_from: Option<(u64, u64)>,
    },
    /// Record prompt `prompt` saying `text` at the end of `session`.
    Record {
        prompt: u64,
        session: u64,
        text: &'static str,
    },
}
