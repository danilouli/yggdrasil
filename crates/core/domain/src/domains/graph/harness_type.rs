/// A harness a session runs in when it is mounted: where an agent works with its tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Harness {
    ClaudeCode,
    Cursor,
}
