use crate::domains::graph::{GraphStep, sample};

use super::entry::any_graph_steps;

#[test]
fn gives_up_to_twelve_steps_of_both_kinds() {
    let runs = sample(&any_graph_steps(), 100);
    assert!(runs.iter().all(|steps| steps.len() <= 12));
    let steps: Vec<&GraphStep> = runs.iter().flatten().collect();
    assert!(
        steps
            .iter()
            .any(|step| matches!(step, GraphStep::AddSession(_)))
    );
    assert!(
        steps
            .iter()
            .any(|step| matches!(step, GraphStep::AppendPrompt(_)))
    );
}
