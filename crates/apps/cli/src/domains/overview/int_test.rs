use super::{DEMO_STEPS, render_graph, seed_demo};

#[test]
fn the_demo_renders_its_fork() {
    let text = render_graph(&seed_demo(&DEMO_STEPS).unwrap().graph());
    assert!(
        text.contains("session 2 (Cursor, forked from session 1 #2)"),
        "{text}"
    );
}
