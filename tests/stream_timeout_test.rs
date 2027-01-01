//! The configured timeout bounds silence on a stream, not the stream's length.

use futures::StreamExt;
use serde_json::{json, Value};
use threatflux_anthropic_sdk::{models::MessageRequest, Client, Config, RequestOptions};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::{sleep, Duration, Instant},
};

const STEP: Duration = Duration::from_millis(150);

fn frame(event: &Value) -> Vec<u8> {
    format!(
        "event: {}\ndata: {}\n\n",
        event["type"].as_str().unwrap(),
        event
    )
    .into_bytes()
}

/// Serve one message stream that sends a frame every [`STEP`], then either ends
/// it or goes quiet while holding the connection open.
async fn slow_server(text_frames: usize, finish: bool) -> String {
    serve(text_frames, finish, STEP).await
}

async fn serve(text_frames: usize, finish: bool, step: Duration) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buffer = [0; 8192];
        let _ = socket.read(&mut buffer).await;
        socket
            .write_all(
                b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n",
            )
            .await
            .unwrap();
        let mut frames = vec![
            json!({"type":"message_start","message":{"id":"msg_1","type":"message","role":"assistant","model":"claude-opus-5-6","content":[],"stop_reason":null,"stop_sequence":null,"usage":{"input_tokens":1,"output_tokens":0}}}),
            json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
        ];
        frames.extend((0..text_frames).map(|_| {
            json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"x"}})
        }));
        if finish {
            frames.extend([
                json!({"type":"content_block_stop","index":0}),
                json!({"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":2}}),
                json!({"type":"message_stop"}),
            ]);
        }
        for event in &frames {
            if socket.write_all(&frame(event)).await.is_err() {
                return;
            }
            sleep(step).await;
        }
        if !finish {
            sleep(Duration::from_secs(30)).await;
        }
    });
    uri
}

fn client(uri: &str) -> Client {
    Client::new(
        Config::new("sk-ant-test-key")
            .unwrap()
            .with_base_url(uri.parse().unwrap())
            .with_timeout(Duration::from_secs(1)),
    )
}

fn request() -> MessageRequest {
    MessageRequest::new().add_user_message("Hello")
}

#[tokio::test]
async fn a_stream_outlives_the_configured_timeout_while_data_arrives() {
    let uri = slow_server(8, true).await;
    let started = Instant::now();
    let text = client(&uri)
        .messages()
        .create_stream(request(), None)
        .await
        .unwrap()
        .collect_text()
        .await
        .unwrap();
    assert_eq!(text, "xxxxxxxx");
    assert!(started.elapsed() > Duration::from_secs(1));
}

#[tokio::test]
async fn a_silent_stream_fails_after_the_configured_timeout() {
    let uri = slow_server(1, false).await;
    let started = Instant::now();
    let result = client(&uri)
        .messages()
        .create_stream(request(), None)
        .await
        .unwrap()
        .collect_text()
        .await;
    assert!(result.is_err());
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[tokio::test]
async fn a_request_timeout_is_a_deadline_for_the_whole_stream() {
    let uri = slow_server(40, true).await;
    let options = RequestOptions::new().with_timeout(Duration::from_millis(600));
    let mut stream = client(&uri)
        .messages()
        .create_stream(request(), Some(options))
        .await
        .unwrap();
    let mut failed = false;
    while let Some(event) = stream.next().await {
        failed |= event.is_err();
    }
    assert!(failed);
}

/// The gaps between frames are longer than the configured second.
#[tokio::test]
async fn a_longer_request_timeout_replaces_the_configured_one() {
    let uri = serve(0, true, Duration::from_millis(1300)).await;
    let options = RequestOptions::new().with_timeout(Duration::from_secs(20));
    let message = client(&uri)
        .messages()
        .create_stream(request(), Some(options))
        .await
        .unwrap()
        .collect_message()
        .await
        .unwrap();
    assert_eq!(message.usage.output_tokens, 2);
}

/// The server accepts the connection and never answers the TLS handshake,
/// which counts as connecting.
#[tokio::test]
async fn a_request_timeout_also_covers_a_slow_connection() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("https://{}", listener.local_addr().unwrap());
    let wait = |options: RequestOptions| {
        let client = client(&uri);
        async move {
            let started = Instant::now();
            let options = options.no_retry();
            assert!(client.models().get("m", Some(options)).await.is_err());
            started.elapsed()
        }
    };
    let longer = RequestOptions::new().with_timeout(Duration::from_millis(2500));
    let (longer, configured) = tokio::join!(wait(longer), wait(RequestOptions::new()));
    assert!(longer >= Duration::from_millis(2400), "{longer:?}");
    assert!(configured < Duration::from_millis(2000), "{configured:?}");
}
