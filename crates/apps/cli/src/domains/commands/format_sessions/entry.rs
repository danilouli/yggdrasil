use ygg_domain::harness::DiscoveredSessions;

use crate::domains::commands::CommandOutput;

/// Renders `discovered` for `ygg sessions`. Text: one `<harness>:<native-id>  <project>` line per
/// session on stdout, keys padded to the widest, and one `warning [<harness>] <path>: <detail>`
/// line per warning on stderr. JSON: a `SessionsOutputDto` on stdout, warnings included, nothing
/// on stderr.
pub fn format_sessions(discovered: &DiscoveredSessions, json: bool) -> CommandOutput {
    todo!("pending impl: {discovered:?} {json}")
}
