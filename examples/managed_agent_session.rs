//! Managed Agents: start a session, send it a message and stream its events.
//!
//! Requires ANTHROPIC_API_KEY, and ANTHROPIC_AGENT_ID and ANTHROPIC_ENVIRONMENT_ID
//! of an agent and an environment that exist. The run uses tokens.
//!
//! It answers no tool request: when the agent waits for one, it says so and
//! ends. A run that stops before the agent is done is an error. It archives the
//! session in every case, after an error too.

use futures::StreamExt;
use std::{io::Write, time::Duration};
use threatflux_anthropic_sdk::{
    models::managed_agents::{SendEvent, SessionCreateRequest, SessionEvent, SessionStopReason},
    AnthropicError, Client, ContentBlock, Result, SessionEventStream,
};

const QUESTION: &str = "Which files are in your working directory?";
const POLL_INTERVAL: Duration = Duration::from_millis(500);
const MAX_WAIT: Duration = Duration::from_secs(10);

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?;
    let agent_id = required(
        "ANTHROPIC_AGENT_ID",
        std::env::var("ANTHROPIC_AGENT_ID").ok(),
    )?;
    let environment_id = required(
        "ANTHROPIC_ENVIRONMENT_ID",
        std::env::var("ANTHROPIC_ENVIRONMENT_ID").ok(),
    )?;
    run(
        &client,
        &agent_id,
        &environment_id,
        &mut std::io::stdout().lock(),
    )
    .await?;
    Ok(())
}

/// The ID in a variable, or an error that says which variable to set.
pub fn required(name: &str, value: Option<String>) -> std::result::Result<String, String> {
    value
        .filter(|id| !id.trim().is_empty())
        .ok_or_else(|| format!("Set {name} to an existing ID. No session was started."))
}

/// Ask one question in a new session, and archive the session whatever happens.
pub async fn run(
    client: &Client,
    agent_id: &str,
    environment_id: &str,
    out: &mut impl Write,
) -> Result<()> {
    let request = SessionCreateRequest::new(agent_id, environment_id).title("SDK example");
    let session = client.sessions().create(request, None).await?;

    let asked = ask(client, &session.id, out).await;
    // After an error the agent can still be working, so there is no point in
    // waiting for it to finish.
    let max_wait = if asked.is_ok() {
        MAX_WAIT
    } else {
        Duration::ZERO
    };
    let closed = close(client, &session.id, max_wait, out).await;
    if let (Err(_), Err(error)) = (&asked, &closed) {
        eprintln!("Closing session {} failed too: {error}", session.id);
    }
    // The first error is the one that explains the run.
    asked.and(closed)
}

async fn ask(client: &Client, session_id: &str, out: &mut impl Write) -> Result<()> {
    writeln!(out, "Session {session_id}")?;
    // The stream starts with the next event, so open it before sending.
    let events = client.sessions().events(session_id);
    let stream = events.stream(None).await?;
    events.send(SendEvent::user_text(QUESTION), None).await?;
    print_until_idle(stream, out).await
}

/// The API refuses to archive a session that is running. The status can also
/// follow the idle event a little later, so wait for it.
async fn close(
    client: &Client,
    session_id: &str,
    max_wait: Duration,
    out: &mut impl Write,
) -> Result<()> {
    let sessions = client.sessions();
    let resting = sessions
        .wait_until_idle(session_id, POLL_INTERVAL, max_wait)
        .await;
    if resting.is_err() {
        // Try to stop the agent. If that fails too, archiving says why.
        if sessions.events(session_id).interrupt(None).await.is_ok() {
            let _ = sessions
                .wait_until_idle(session_id, POLL_INTERVAL, MAX_WAIT)
                .await;
        }
    }
    sessions.archive(session_id, None).await?;
    writeln!(out, "Session archived")?;
    Ok(())
}

async fn print_until_idle(mut stream: SessionEventStream, out: &mut impl Write) -> Result<()> {
    while let Some(event) = stream.next().await {
        match event? {
            SessionEvent::AgentMessage { content, .. } => {
                for block in content {
                    if let ContentBlock::Text { text, .. } = block {
                        writeln!(out, "{text}")?;
                    }
                }
            }
            SessionEvent::AgentToolUse { name, .. } => writeln!(out, "[tool: {name}]")?,
            SessionEvent::SessionError { error, .. } => writeln!(out, "Error: {}", error.message)?,
            SessionEvent::SessionStatusIdle { stop_reason, .. } => {
                return print_stop(&stop_reason, out);
            }
            SessionEvent::SessionStatusTerminated { .. } => {
                return Err(AnthropicError::stream(
                    "The session ended before the agent was done",
                ));
            }
            _ => {}
        }
    }
    // An application would list the events to see what followed.
    Err(AnthropicError::stream(
        "The stream closed before the agent stopped",
    ))
}

fn print_stop(stop_reason: &SessionStopReason, out: &mut impl Write) -> Result<()> {
    match stop_reason {
        SessionStopReason::EndTurn => writeln!(out, "Done")?,
        // An application would answer with `confirm_tool` or `custom_tool_result`.
        SessionStopReason::RequiresAction { event_ids } => writeln!(
            out,
            "The agent waits for an answer to {}.\n\
             This example ends here without answering the tool request.",
            event_ids.join(", ")
        )?,
        // The retries or the budget are used up, or the model refused.
        other => {
            return Err(AnthropicError::stream(format!(
                "The agent stopped before it was done: {other:?}"
            )))
        }
    }
    Ok(())
}
