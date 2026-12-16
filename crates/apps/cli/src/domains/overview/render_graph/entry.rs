use ygg_domain::graph::{Graph, Merge, Session, TurnRef};

fn named(point: TurnRef) -> String {
    format!("session {} #{}", point.session.0, point.turn.0)
}

fn session_line(session: &Session) -> String {
    let fork = session
        .forked_from
        .map_or_else(String::new, |from| format!(", forked from {}", named(from)));
    let (id, agent) = (session.id.0, session.agent.0);
    format!("session {id} (agent {agent}{fork})")
}

fn merge_line(merge: &Merge) -> String {
    format!("  {} => {}", named(merge.from), named(merge.into))
}

/// Renders `graph` as text: each session with its turns, then the merges, if any.
pub fn render_graph(graph: &Graph) -> String {
    let mut lines = Vec::new();
    for session in &graph.sessions {
        lines.push(session_line(session));
        let turns = session.turns.iter();
        lines.extend(turns.map(|p| format!("  #{} {}", p.id.0, p.text)));
    }
    if !graph.merges.is_empty() {
        lines.push("merges".to_owned());
        lines.extend(graph.merges.iter().map(merge_line));
    }
    lines.join("\n") + "\n"
}
