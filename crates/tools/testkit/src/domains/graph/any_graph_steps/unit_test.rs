use ygg_domain::graph::PromptRef;

use crate::domains::graph::{GraphStep, sample};

use super::entry::any_graph_steps;

#[test]
fn gives_up_to_twelve_steps_of_both_kinds() {
    let runs = sample(&any_graph_steps(), 100);
    assert!(runs.iter().all(|steps| steps.len() <= 12));
    let steps: Vec<&GraphStep> = runs.iter().flatten().collect();
    let sessions = steps
        .iter()
        .filter(|step| matches!(step, GraphStep::AddSession(_)));
    let prompts = steps
        .iter()
        .filter(|step| matches!(step, GraphStep::AppendPrompt(..)));
    assert!(sessions.count() > 0 && prompts.count() > 0);
}

/// Whether some fork in `steps` names a prompt an earlier step sent.
fn forks_from_a_sent_prompt(steps: &[GraphStep]) -> bool {
    let mut sent: Vec<PromptRef> = Vec::new();
    for step in steps {
        match step {
            GraphStep::AppendPrompt(session, prompt) => sent.push(PromptRef {
                session: *session,
                prompt: prompt.id,
            }),
            GraphStep::AddSession(session) => {
                if session
                    .forked_from
                    .is_some_and(|point| sent.contains(&point))
                {
                    return true;
                }
            }
        }
    }
    false
}

#[test]
fn often_forks_from_a_prompt_an_earlier_step_sent() {
    let runs = sample(&any_graph_steps(), 200);
    let aimed = runs.iter().filter(|steps| forks_from_a_sent_prompt(steps));
    assert!(aimed.count() >= 50);
}
