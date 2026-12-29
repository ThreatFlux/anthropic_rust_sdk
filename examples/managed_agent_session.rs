//! Managed Agents: start a session, send it a message and stream its events.
//!
//! Requires ANTHROPIC_API_KEY, and ANTHROPIC_AGENT_ID and ANTHROPIC_ENVIRONMENT_ID
//! of an agent and an environment that exist. The run uses tokens. It approves
//! no tool call, and archives the session at the end.

use futures::StreamExt;
use threatflux_anthropic_sdk::{
    models::managed_agents::{SendEvent, SessionCreateRequest, SessionEvent, SessionStopReason},
    Client, ContentBlock, Result, SessionEventStream,
};

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let client = Client::from_env()?;
    let agent_id = std::env::var("ANTHROPIC_AGENT_ID")?;
    let environment_id = std::env::var("ANTHROPIC_ENVIRONMENT_ID")?;

    let request = SessionCreateRequest::new(agent_id.as_str(), environment_id).title("SDK example");
    let session = client.sessions().create(request, None).await?;
    println!("Session {}", session.id);

    // The stream starts with the next event, so open it before sending.
    let events = client.sessions().events(&session.id);
    let stream = events.stream(None).await?;
    let question = "Which files are in your working directory?";
    events.send(SendEvent::user_text(question), None).await?;
    print_until_idle(stream).await?;

    client.sessions().archive(&session.id, None).await?;
    Ok(())
}

async fn print_until_idle(mut stream: SessionEventStream) -> Result<()> {
    while let Some(event) = stream.next().await {
        match event? {
            SessionEvent::AgentMessage { content, .. } => {
                for block in content {
                    if let ContentBlock::Text { text, .. } = block {
                        println!("{text}");
                    }
                }
            }
            SessionEvent::AgentToolUse { name, .. } => println!("[tool: {name}]"),
            SessionEvent::SessionError { error, .. } => eprintln!("Error: {}", error.message),
            SessionEvent::SessionStatusIdle { stop_reason, .. } => {
                match stop_reason {
                    SessionStopReason::EndTurn => println!("Done"),
                    // Answer these events with `confirm_tool` or `custom_tool_result`.
                    SessionStopReason::RequiresAction { event_ids } => {
                        println!("Waiting for an answer to {event_ids:?}");
                    }
                    other => println!("Stopped: {other:?}"),
                }
                return Ok(());
            }
            SessionEvent::SessionStatusTerminated { .. } => {
                println!("The session has ended");
                return Ok(());
            }
            _ => {}
        }
    }
    println!("The stream closed early. List the events to see what followed.");
    Ok(())
}
