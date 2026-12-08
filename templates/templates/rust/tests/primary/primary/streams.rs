use crate::support::{httpbin_url, record_test, serve, Canned};
use openapi::models::operations;
use openapi::SDK;

#[tokio::test]
async fn jsonl_yields_short_first_record_while_the_connection_is_open() {
    use std::time::Duration;
    use tokio::io::AsyncWriteExt;
    use tokio::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        crate::support::read_request(&mut socket).await;
        let response = concat!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\n",
            "Transfer-Encoding: chunked\r\n\r\n",
            "2\r\n1\n\r\n",
        );
        socket.write_all(response.as_bytes()).await.unwrap();
        std::future::pending::<()>().await;
    });
    let sdk = SDK::builder().server_url(url).build().unwrap();
    let mut lines = sdk.jsonl().jsonl_numbers().send().await.unwrap();
    let item = tokio::time::timeout(Duration::from_secs(2), lines.next()).await;
    server.abort();
    assert_eq!(
        item.expect("first record was buffered").unwrap().unwrap(),
        1
    );
}

#[tokio::test]
async fn event_stream_json_data() {
    record_test("event-stream-json-data");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let mut events = sdk.eventstreams().json().send().await.unwrap();
    let mut contents = Vec::new();
    while let Some(event) = events.next().await {
        contents.push(event.unwrap().data.content);
    }

    assert_eq!(contents.len(), 4);
    assert_eq!(contents.concat(), "Hello world!");
}

#[tokio::test]
async fn event_stream_text_data() {
    record_test("event-stream-text-data");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let mut events = sdk.eventstreams().text().send().await.unwrap();
    let mut contents = Vec::new();
    while let Some(event) = events.next().await {
        contents.push(event.unwrap().data);
    }

    assert_eq!(contents.len(), 4);
    assert_eq!(contents.concat(), "Hello world!");
}

#[tokio::test]
async fn event_stream_multiline_data() {
    record_test("event-stream-multiline-data");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let mut events = sdk.eventstreams().multiline().send().await.unwrap();

    assert_eq!(events.next().await.unwrap().unwrap().data, "YHOO\n+2\n10");
    assert!(events.next().await.is_none());
}

#[tokio::test]
async fn event_stream_chat_skip_sentinel() {
    record_test("event-stream-chat-skip-sentinel");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let mut events = sdk
        .eventstreams()
        .chat_skip_sentinel(operations::ChatSkipSentinelRequestBody::new(
            "Print test content",
        ))
        .send()
        .await
        .unwrap();
    let mut contents = Vec::new();
    while let Some(event) = events.next().await {
        contents.push(event.unwrap().data.content);
    }

    assert_eq!(contents, ["Hello", " ", "world", "!"]);
}

#[tokio::test]
async fn jsonl_stream_data() {
    record_test("jsonl-stream-data-envelope-http-responses");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let mut lines = sdk.jsonl().jsonl_stream().send().await.unwrap();

    let first = lines.next().await.unwrap().unwrap();
    assert_eq!(first.name.as_deref(), Some("Peter"));
    assert_eq!(first.skills.unwrap(), ["Go", "Python"]);

    let second = lines.next().await.unwrap().unwrap();
    assert_eq!(second.name.as_deref(), Some("John"));
    assert_eq!(second.skills.unwrap(), ["Go", "Rust"]);

    assert!(lines.next().await.is_none());
}

#[tokio::test]
async fn event_stream_truncated_before_sentinel() {
    record_test("event-stream-truncated-before-sentinel");

    let sdk = SDK::builder().build().unwrap();
    let first = "data: {\"content\":\"hello\"}\n\n";
    for (tail, complete) in [
        ("", false),
        ("data: {\"content\":", false),
        ("data: {\"content\":\"partial frame\"}\n", false),
        ("data: [DONE]\n", true),
        ("data: [DONE]\n\n", true),
    ] {
        let response = Canned::json(200, &format!("{first}{tail}"))
            .header("content-type", "text/event-stream");
        let (base, _) = serve(vec![response]).await;
        let mut events = sdk
            .eventstreams()
            .chat_skip_sentinel(operations::ChatSkipSentinelRequestBody::new("test"))
            .server_url(base)
            .send()
            .await
            .unwrap();

        assert_eq!(events.next().await.unwrap().unwrap().data.content, "hello");
        if !complete {
            assert!(
                matches!(
                    events.next().await,
                    Some(Err(openapi::Error::TruncatedStream))
                ),
                "tail {tail:?}"
            );
        }
        assert!(events.next().await.is_none(), "tail {tail:?}");
    }
}

#[tokio::test]
async fn streams_without_a_sentinel_flush_the_last_item_at_eof() {
    let sdk = SDK::builder().build().unwrap();
    let (base, _) = serve(vec![
        Canned::json(200, "data: tail").header("content-type", "text/event-stream"),
        Canned::json(200, r#"{"name":"tail"}"#).header("content-type", "application/x-ndjson"),
    ])
    .await;
    let mut events = sdk
        .eventstreams()
        .text()
        .server_url(&base)
        .send()
        .await
        .unwrap();
    assert_eq!(events.next().await.unwrap().unwrap().data, "tail");
    assert!(events.next().await.is_none());

    let mut lines = sdk
        .jsonl()
        .jsonl_stream()
        .server_url(base)
        .send()
        .await
        .unwrap();
    assert_eq!(
        lines.next().await.unwrap().unwrap().name.as_deref(),
        Some("tail")
    );
    assert!(lines.next().await.is_none());
}
