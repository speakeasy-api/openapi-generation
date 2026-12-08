use crate::support::{httpbin_url, record_test};
use openapi::models::operations;
use openapi::SDK;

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
        .chat_skip_sentinel(operations::ChatSkipSentinelRequestBody::new("Print test content"))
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
