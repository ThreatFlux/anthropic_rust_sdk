//! Runs that start by continuing a paused reply.

use super::{
    background::{stopped as stopped_build, *},
    *,
};
use threatflux_anthropic_sdk::{
    models::{common::Role, message::FallbackCreditToken, Message, Resumption},
    tool_runner::ToolRunnerResult,
};

/// For a model that takes no prefill, but does take a paused reply back.
fn current_request() -> MessageRequest {
    request().model("claude-opus-5-6")
}

fn note(text: &str) -> Value {
    json!({"type":"text","text":text})
}

fn calculate(id: &str, value: i64) -> Value {
    tool_call(id, "calculate", json!({"value": value}))
}

/// A reply that stopped at a limit, with a token to continue it.
fn paused(content: Vec<Value>, token: &str) -> Value {
    let mut paused = response(content, Some("max_tokens"));
    paused["stop_details"] =
        json!({"type":"max_tokens","resumption":{"type":"available","token":token}});
    paused["incomplete_content"] = json!([]);
    paused
}

async fn run(
    replies: Vec<Value>,
    request: MessageRequest,
    registry: ToolRegistry,
) -> (ToolRunnerResult, Vec<Value>) {
    let server = MockServer::start().await;
    sequence(&server, replies).await;
    let runner = runner(&server, registry, ToolRunnerOptions::default());
    let result = runner.run(request, None).await;
    (result, wire(&server).await)
}

fn counting() -> ToolRegistry {
    counting_registry(Arc::default())
}

/// A paused reply and its token go back once. The next request holds the whole
/// turn in one message, answers the calls from before the pause as well, and can
/// still be paused.
#[tokio::test]
async fn a_token_is_sent_once_and_the_calls_before_the_pause_run_too() {
    let before = vec![note("One moment."), calculate("a", 1)];
    let start = current_request().resumption(Resumption::enabled());
    let (stopped, _) = run(vec![paused(before.clone(), "token_1")], start, counting()).await;
    assert_eq!(stopped.termination, ToolRunnerTermination::MaxTokens);
    // The history ends with the paused reply, as the API wants it back.
    assert_eq!(stopped.messages.len(), 2);
    assert!(stopped.started_calls.is_empty());

    for after in [vec![calculate("b", 2)], vec![note("Done.")], vec![]] {
        let mut again = current_request().resumption(Resumption::from_token("token_1"));
        again.messages = stopped.messages.clone();
        let replies = vec![response(after.clone(), Some("tool_use")), text("done")];
        let (result, sent) = run(replies, again, counting()).await;
        assert_eq!(result.termination, ToolRunnerTermination::EndTurn);

        let resumption = |request: &Value| request["resumption"].clone();
        assert_eq!(
            resumption(&sent[0]),
            json!({"type":"enabled","token":"token_1"})
        );
        assert_eq!(resumption(&sent[1]), json!({"type":"enabled"}));

        assert_eq!(sent[0]["messages"][1]["content"], json!(before));
        let turn = [before.clone(), after.clone()].concat();
        assert_eq!(sent[1]["messages"][1]["content"], json!(turn));
        let mut answers = vec![tool_result("a", "2")];
        if turn.iter().any(|block| block["id"] == "b") {
            answers.push(tool_result("b", "4"));
        }
        assert_eq!(sent[1]["messages"].as_array().unwrap().len(), 3);
        assert_eq!(sent[1]["messages"][2]["content"], json!(answers));
    }
}

#[tokio::test]
async fn a_failed_resume_leaves_the_paused_reply_as_it_was() {
    let mut again = current_request().resumption(Resumption::from_token("token_1"));
    let turn = serde_json::from_value(json!([calculate("a", 1)])).unwrap();
    again.messages.push(Message::new(Role::Assistant, turn));
    let messages = again.messages.clone();
    // This reply cannot be read.
    let (result, _) = run(vec![json!({})], again, counting()).await;
    assert_eq!(result.termination, ToolRunnerTermination::TransportFailed);
    assert_eq!(result.messages, messages);
}

/// The API takes the token only if nothing follows the paused reply.
#[tokio::test]
async fn nothing_follows_a_paused_reply() {
    let wait = tool_call("w", "wait", json!({}));
    let builds = || build_registry(|_| async { Ok(ToolResultContent::Text("built".into())) });
    for (content, registry, expected) in [
        (vec![wait], builds(), 2),
        // Without a complete block there is nothing to send back.
        (vec![], builds(), 1),
        (vec![], counting(), 1),
    ] {
        let (result, _) = run(vec![paused(content, "token_1")], request(), registry).await;
        assert_eq!(result.termination, ToolRunnerTermination::MaxTokens);
        assert_eq!(result.messages.len(), expected);
        assert!(result.unsent_results.is_empty());
    }
}

/// The final result of a background call that is still open at the pause comes
/// apart, and the history can be continued as it is.
#[tokio::test]
async fn a_pause_with_an_open_background_call_can_be_continued() {
    let registry = || {
        let mut registry = build_registry(|_| futures::future::pending());
        let found = |_: Input| async { Ok(ToolResultContent::Text("found".into())) };
        registry.register_typed(tool("lookup"), found).unwrap();
        registry
    };
    let lookup = tool_call("b", "lookup", json!({"value": 1}));
    let replies = vec![call("a", "build"), paused(vec![lookup.clone()], "token_1")];
    let (stopped, _) = run(replies, current_request(), registry()).await;
    assert_eq!(stopped.termination, ToolRunnerTermination::MaxTokens);
    assert_eq!(json!(stopped.unsent_results), json!([stopped_build("a")]));
    assert_eq!(json!(stopped.messages)[2]["content"], json!([running("a")]));
    assert_eq!(json!(stopped.messages)[3]["content"], json!([lookup]));
    assert_eq!(stopped.messages.len(), 4);

    let mut again = current_request().resumption(Resumption::from_token("token_1"));
    again.messages = stopped.messages.clone();
    let replies = vec![response(vec![], Some("tool_use")), text("done")];
    let (result, sent) = run(replies, again, registry()).await;
    assert_eq!(result.termination, ToolRunnerTermination::EndTurn);
    assert_eq!(sent[0]["messages"], json!(stopped.messages));
    assert_eq!(last(&sent[1]), &json!([tool_result("b", "found")]));
}

#[tokio::test]
async fn a_call_before_a_fallback_is_skipped_with_the_resumption_beta() {
    let fallback = json!({"type":"fallback","from":{"model":"one"},"to":{"model":"two"},
                          "trigger":{"type":"refusal","category":"cyber"}});
    let content = vec![calculate("a", 1), fallback, calculate("b", 2)];
    for (has_beta, expected) in [(true, vec!["b"]), (false, vec!["a", "b"])] {
        let mut reply = response(content.clone(), Some("tool_use"));
        if has_beta {
            reply["incomplete_content"] = json!(null);
        }
        let (result, sent) = run(vec![reply, text("done")], request(), counting()).await;
        assert_eq!(result.started_calls, expected);
        let answers = last(&sent[1]).as_array().unwrap();
        assert_eq!(answers.len(), expected.len());
    }
}

#[tokio::test]
async fn a_fallback_credit_token_is_sent_once() {
    let mut request = request();
    request.fallback_credit_token = Some(FallbackCreditToken::new("credit_1"));
    let replies = vec![call("a", "calculate"), text("done")];
    let (_, sent) = run(replies, request, counting()).await;
    assert_eq!(sent[0]["fallback_credit_token"], "credit_1");
    assert!(sent[1].get("fallback_credit_token").is_none());
}
