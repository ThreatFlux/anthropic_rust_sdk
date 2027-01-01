//! An unsuccessful response reaches the caller without its whole body.

use std::time::Duration;
use threatflux_anthropic_sdk::{AnthropicError, Client, Config, MessageRequest};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    time::{sleep, timeout},
};

const LIMIT: usize = 64 * 1024;

/// Answer every request with an error that starts with `body`, and hold the
/// connection open without ending the response.
async fn unfinished(body: String) -> Client {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let uri = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let body = body.clone();
            tokio::spawn(async move {
                let _ = socket.read(&mut [0; 8192]).await;
                let head = "HTTP/1.1 503 Service Unavailable\r\nrequest-id: req_1\r\n\
                            retry-after: 7\r\nx-should-retry: false\r\nconnection: close\r\n\r\n";
                let _ = socket.write_all(head.as_bytes()).await;
                let _ = socket.write_all(body.as_bytes()).await;
                sleep(Duration::from_secs(60)).await;
            });
        }
    });
    let config = Config::new("sk-ant-test").unwrap();
    Client::new(config.with_base_url(uri.parse().unwrap()))
}

/// The error has to arrive long before the server ends the response.
async fn soon<T>(call: impl std::future::Future<Output = Result<T, AnthropicError>>) -> String {
    let result = timeout(Duration::from_secs(5), call).await;
    let error = result
        .expect("the error waited for the body")
        .err()
        .unwrap();
    assert_eq!(error.status_code(), Some(503));
    assert_eq!(error.request_id(), Some("req_1"));
    assert_eq!(error.retry_after(), Some(Duration::from_secs(7)));
    assert_eq!(error.api_details().unwrap().should_retry, Some(false));
    let AnthropicError::Api { message, .. } = error else {
        panic!("not an API error");
    };
    message
}

#[tokio::test]
async fn a_long_error_body_is_cut_off() {
    let client = unfinished("é".repeat(LIMIT)).await;
    let batches = client.message_batches();
    let request = || MessageRequest::new().add_user_message("Hello");
    let messages = [
        soon(batches.results_stream("batch_1", None)).await,
        soon(batches.results_raw("batch_1", None)).await,
        soon(client.messages().create_stream(request(), None)).await,
        soon(client.messages().create(request(), None)).await,
        soon(client.files().download("file_1", None)).await,
    ];
    for message in messages {
        let kept = message.strip_suffix(" [the rest of the body was not read]");
        assert_eq!(kept.unwrap(), "é".repeat(LIMIT / 2));
    }
}

#[tokio::test]
async fn a_documented_error_longer_than_the_limit_keeps_its_headers() {
    let long = "x".repeat(LIMIT);
    let body =
        format!(r#"{{"type":"error","error":{{"type":"overloaded_error","message":"{long}"}}}}"#);
    let client = unfinished(body).await;
    let message = soon(client.message_batches().results_stream("batch_1", None)).await;
    assert!(message.contains("overloaded_error"));
    assert!(message.len() < LIMIT + 100);
}
