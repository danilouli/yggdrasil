use ygg_domain::graph::{Graph, Harness, Merge, Mount, Session, TurnRef};

fn named(point: TurnRef) -> String {
    format!("session {} #{}", point.session.0, point.turn.0)
}

fn harness_name(harness: Harness) -> &'static str {
    match harness {
        Harness::ClaudeCode => "Claude Code",
        Harness::Dsh => "dsh",
    }
}

fn session_line(session: &Session) -> String {
    let fork = session
        .forked_from
        .map_or_else(String::new, |from| format!(", forked from {}", named(from)));
    let unmounted = if session.mount == Mount::Unmounted {
        ", unmounted"
    } else {
        ""
    };
    let harness = harness_name(session.harness);
    format!("session {} ({harness}{fork}{unmounted})", session.id.0)
}

fn merge_line(merge: &Merge) -> String {
    format!("  {} => {}", named(merge.from), named(merge.into))
}

/// Renders `graph` as text: each session with its harness and its turns' prompts, then the
/// merges, if any.
pub fn render_graph(graph: &Graph) -> String {
    let mut lines = Vec::new();
    for session in &graph.sessions {
        lines.push(session_line(session));
        let turns = session.turns.iter();
        lines.extend(turns.map(|turn| format!("  #{} {}", turn.id.0, turn.prompt.content)));
    }
    if !graph.merges.is_empty() {
        lines.push("merges".to_owned());
        lines.extend(graph.merges.iter().map(merge_line));
    }
    lines.join("\n") + "\n"
}
