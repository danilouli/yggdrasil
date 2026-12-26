use ygg_domain::graph::Session;
use ygg_domain::harness::SessionHandle;

use crate::domains::commands::CommandOutput;

/// Renders `session`, imported from `handle`, for `ygg show`, every prompt and reply in full.
/// Text: a `session <key> (<harness name>, <project>)` header, then per turn a `#<id> prompt:` and
/// a `#<id> reply:` label indented by 2, each followed by its content's lines indented by 4. JSON:
/// a `ShowOutputDto` on stdout. Nothing on stderr.
pub fn format_show(handle: &SessionHandle, session: &Session, json: bool) -> CommandOutput {
    todo!("pending impl: {handle:?} {session:?} {json}")
}
