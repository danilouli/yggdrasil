use proptest::collection::vec;
use proptest::prelude::*;
use ygg_domain::graph::{PromptRef, SessionId};

use crate::domains::graph::{GraphStep, ID_RANGE, any_prompt, any_session};

/// A step, whether to aim its reference at something an earlier step made, and which one.
type Draft = (GraphStep, bool, usize);

/// What the steps so far opened and sent: the targets an aimed step picks from.
#[derive(Default)]
struct Seen {
    sessions: Vec<SessionId>,
    prompts: Vec<PromptRef>,
}

fn pick<T: Copy>(seen: &[T], index: usize) -> Option<T> {
    (!seen.is_empty()).then(|| seen[index % seen.len()])
}

/// Points an aimed step at an earlier session or prompt, then records what it names.
fn aim(seen: &mut Seen, (step, aimed, index): Draft) -> GraphStep {
    match step {
        GraphStep::AddSession(mut session) => {
            if aimed && session.forked_from.is_some() {
                session.forked_from = pick(&seen.prompts, index).or(session.forked_from);
            }
            seen.sessions.push(session.id);
            GraphStep::AddSession(session)
        }
        GraphStep::AppendPrompt(raw, prompt) => {
            let session = if aimed {
                pick(&seen.sessions, index)
            } else {
                None
            };
            let session = session.unwrap_or(raw);
            let sent = PromptRef {
                session,
                prompt: prompt.id,
            };
            seen.prompts.push(sent);
            GraphStep::AppendPrompt(session, prompt)
        }
    }
}

fn any_draft() -> impl Strategy<Value = Draft> {
    let append = (ID_RANGE, any_prompt());
    let step = prop_oneof![
        any_session().prop_map(GraphStep::AddSession),
        append.prop_map(|(session, prompt)| GraphStep::AppendPrompt(SessionId(session), prompt)),
    ];
    (step, prop::bool::weighted(0.75), any::<usize>())
}

/// Any sequence of up to 12 steps, as data. Three steps in four name what an earlier step opened
/// or sent (an append its session, a fork its prompt), so forks and long sessions are common;
/// the others keep their raw ids from [`ID_RANGE`], so refusals happen too. Nothing here knows
/// which steps the graph accepts: apply them with the code under test.
pub fn any_graph_steps() -> impl Strategy<Value = Vec<GraphStep>> {
    vec(any_draft(), 0..=12).prop_map(|drafts| {
        let mut seen = Seen::default();
        drafts
            .into_iter()
            .map(|draft| aim(&mut seen, draft))
            .collect()
    })
}
