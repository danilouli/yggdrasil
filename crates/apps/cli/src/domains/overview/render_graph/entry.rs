use ygg_domain::graph::{Edge, Graph, Session};

fn session_line(session: &Session) -> String {
    let fork = session
        .forked_from
        .map_or_else(String::new, |from| format!(", forked from #{}", from.0));
    let (id, agent) = (session.id.0, session.agent.0);
    format!("session {id} (agent {agent}{fork})")
}

fn edge_line(edge: &Edge) -> String {
    match *edge {
        Edge::Next { from, to } => format!("  #{} -> #{}", from.0, to.0),
        Edge::Fork { from, to } => format!("  #{} => #{} (fork)", from.0, to.0),
    }
}

/// Renders `graph` as text: each session with its prompts, then the edges.
pub fn render_graph(graph: &Graph) -> String {
    let mut lines = Vec::new();
    for session in &graph.sessions {
        lines.push(session_line(session));
        let prompts = graph.prompts.iter().filter(|p| p.session == session.id);
        lines.extend(prompts.map(|p| format!("  #{} {}", p.id.0, p.text)));
    }
    lines.push("edges".to_owned());
    lines.extend(graph.edges.iter().map(edge_line));
    lines.join("\n") + "\n"
}
