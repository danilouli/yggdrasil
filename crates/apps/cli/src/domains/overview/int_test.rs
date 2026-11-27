use super::{DEMO_STEPS, render_graph, seed_demo};

#[test]
fn the_demo_renders_its_fork() {
    let text = render_graph(&seed_demo(&DEMO_STEPS).unwrap().graph());
    assert!(
        text.contains("session 2 (agent 2, forked from #2)"),
        "{text}"
    );
    assert!(text.contains("#2 => #4 (fork)"), "{text}");
}
