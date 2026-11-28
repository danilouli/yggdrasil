use ygg_domain::graph::{Graph, Merge, Session};

fn session_line(session: &Session) -> String {
    let fork = session
        .forked_from
        .map_or_else(String::new, |from| format!(", forked from #{}", from.0));
    let (id, agent) = (session.id.0, session.agent.0);
    format!("session {id} (agent {agent}{fork})")
}

fn merge_line(merge: &Merge) -> String {
    let (from, up_to, into) = (merge.from.0, merge.up_to.0, merge.into.0);
    format!("  session {from} up to #{up_to} => #{into}")
}

/// Renders `graph` as text: each session with its prompts, then the merges, if any.
pub fn render_graph(graph: &Graph) -> String {
    let mut lines = Vec::new();
    for session in &graph.sessions {
        lines.push(session_line(session));
        let prompts = graph.prompts.iter().filter(|p| p.session == session.id);
        lines.extend(prompts.map(|p| format!("  #{} {}", p.id.0, p.text)));
    }
    if !graph.merges.is_empty() {
        lines.push("merges".to_owned());
        lines.extend(graph.merges.iter().map(merge_line));
    }
    lines.join("\n") + "\n"
}
