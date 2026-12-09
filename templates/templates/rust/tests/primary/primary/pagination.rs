use crate::support::{httpbin_url, record_test, request_line, serve, Canned};
use openapi::models::{operations, shared};
use openapi::Sdk;

#[tokio::test]
async fn pagination_limit_offset_page_params() {
    record_test("pagination-limit-offset-page-params");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let mut pages = sdk
        .pagination()
        .pagination_limit_offset_page_params(operations::PaginationLimitOffsetPageParamsRequest::new(1))
        .pages();

    assert_eq!(pages.next().await.unwrap().unwrap().result_array.len(), 20);
    assert_eq!(pages.next().await.unwrap().unwrap().result_array.len(), 0);
    assert!(pages.next().await.is_none());
}

#[tokio::test]
async fn pagination_limit_offset_page_body() {
    record_test("pagination-limit-offset-page-body");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let mut pages = sdk
        .pagination()
        .pagination_limit_offset_page_body(shared::LimitOffsetConfig::new().with_page(1).with_limit(15))
        .pages();

    assert_eq!(pages.next().await.unwrap().unwrap().result_array.len(), 15);
    assert!(pages.next().await.unwrap().unwrap().result_array.len() < 15);
    assert!(pages.next().await.is_none());
}

#[tokio::test]
async fn pagination_limit_offset_offset_params() {
    record_test("pagination-limit-offset-offset-params");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let mut pages = sdk
        .pagination()
        .pagination_limit_offset_offset_params(
            operations::PaginationLimitOffsetOffsetParamsRequest::new()
                .with_limit(15)
                .with_offset(0),
        )
        .pages();

    assert_eq!(pages.next().await.unwrap().unwrap().result_array.len(), 15);
    assert_eq!(pages.next().await.unwrap().unwrap().result_array.len(), 5);
    assert!(pages.next().await.is_none());
}

#[tokio::test]
async fn pagination_limit_offset_offset_body() {
    record_test("pagination-limit-offset-offset-body");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let mut pages = sdk
        .pagination()
        .pagination_limit_offset_offset_body(shared::LimitOffsetConfig::new().with_offset(0).with_limit(15))
        .pages();

    assert_eq!(pages.next().await.unwrap().unwrap().result_array.len(), 15);
    assert!(pages.next().await.unwrap().unwrap().result_array.len() < 15);
    assert!(pages.next().await.is_none());
}

#[tokio::test]
async fn pagination_url() {
    record_test("pagination-url");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    for request in [
        operations::PaginationURLParamsRequest::new(3),
        operations::PaginationURLParamsRequest::new(3).with_is_reference_path("true"),
    ] {
        let mut pages = sdk.pagination().pagination_url_params(request).pages();

        assert_eq!(pages.next().await.unwrap().unwrap().result_array.len(), 9);
        assert_eq!(pages.next().await.unwrap().unwrap().result_array.len(), 6);
        assert_eq!(pages.next().await.unwrap().unwrap().result_array.len(), 3);
        assert!(pages.next().await.is_none());
    }
}

#[tokio::test]
async fn pagination_resolves_each_link_against_the_page_that_returned_it() {
    let (base, log) = serve(vec![
        Canned::json(302, "").header("location", "/catalog/items"),
        Canned::json(200, r#"{"numPages":3,"next":"?page=2","resultArray":[1]}"#),
        Canned::json(503, "{}"),
        Canned::json(
            200,
            r#"{"numPages":3,"next":"archive/last","resultArray":[2]}"#,
        ),
        Canned::json(200, r#"{"numPages":3,"resultArray":[3]}"#),
    ])
    .await;
    let sdk = Sdk::builder().build().unwrap();
    let mut pages = sdk
        .pagination()
        .pagination_url_params(operations::PaginationURLParamsRequest::new(3))
        .server_url(base)
        .disable_retries()
        .pages();

    assert_eq!(pages.next().await.unwrap().unwrap().result_array, [1]);
    assert!(matches!(pages.next().await, Some(Err(openapi::Error::Api(e))) if e.status == 503));
    assert_eq!(pages.next().await.unwrap().unwrap().result_array, [2]);
    assert_eq!(pages.next().await.unwrap().unwrap().result_array, [3]);
    assert!(pages.next().await.is_none());
    let requests = log.lock().unwrap();
    assert_eq!(
        requests[1..]
            .iter()
            .map(|req| request_line(req))
            .collect::<Vec<_>>(),
        [
            "GET /catalog/items HTTP/1.1",
            "GET /catalog/items?page=2 HTTP/1.1",
            "GET /catalog/items?page=2 HTTP/1.1",
            "GET /catalog/archive/last HTTP/1.1",
        ]
    );
}

#[tokio::test]
async fn paginated_calls_can_be_awaited_or_return_response_metadata() {
    let body = r#"{"numPages":1,"resultArray":[7]}"#;
    let mut tagged = Canned::json(200, body)
        .header("etag", "\"v2\"")
        .header("vary", "Accept");
    tagged
        .headers
        .push(("vary".to_string(), "Origin".to_string()));
    let (base, log) = serve(vec![
        Canned::json(200, body),
        tagged,
        Canned::json(503, "{}"),
        Canned::json(200, "broken"),
    ])
    .await;
    let sdk = Sdk::builder().build().unwrap();
    let call = || {
        sdk.pagination()
            .pagination_url_params(operations::PaginationURLParamsRequest::new(1))
            .disable_retries()
            .server_url(&base)
    };

    let first = call();
    assert!(log.lock().unwrap().is_empty());
    assert_eq!(first.await.unwrap().result_array, [7]);
    let response = call().send_with_response().await.unwrap();
    assert_eq!(response.status, openapi::reqwest::StatusCode::OK);
    assert_eq!(response.headers["etag"], "\"v2\"");
    assert_eq!(
        response
            .headers
            .get_all("vary")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect::<Vec<_>>(),
        ["Accept", "Origin"]
    );
    assert_eq!(response.body.result_array, [7]);
    assert!(
        matches!(call().send_with_response().await, Err(openapi::Error::Api(e)) if e.status == 503)
    );
    assert!(matches!(call().await, Err(openapi::Error::Decode { .. })));
    assert_eq!(log.lock().unwrap().len(), 4);
}

#[cfg(feature = "stream")]
#[tokio::test]
async fn pager_trait_and_inherent_next_resume_the_same_in_flight_fetch() {
    use futures_core::Stream;
    use std::future::poll_fn;
    use std::pin::Pin;
    use std::time::Duration;
    use tokio::io::AsyncWriteExt;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let sdk = Sdk::builder().build().unwrap();
    let mut pages = sdk
        .pagination()
        .pagination_url_params(operations::PaginationURLParamsRequest::new(1))
        .server_url(url)
        .pages();

    let mut socket = tokio::select! {
        socket = async {
            let (mut socket, _) = listener.accept().await.unwrap();
            crate::support::read_request(&mut socket).await;
            socket
        } => socket,
        _ = poll_fn(|cx| Pin::new(&mut pages).poll_next(cx)) => panic!("page completed before response"),
    };
    let body = r#"{"numPages":1,"resultArray":[42]}"#;
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    socket.write_all(response.as_bytes()).await.unwrap();
    let page = tokio::time::timeout(Duration::from_secs(3), pages.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(page.result_array, [42]);
    assert!(
        poll_fn(|cx| Pin::new(&mut pages).poll_next(cx))
            .await
            .is_none()
    );
    assert!(pages.next_page().await.unwrap().is_none());
}

#[tokio::test]
async fn invalid_initial_request_is_yielded_once() {
    let sdk = Sdk::builder().build().unwrap();
    let mut pages = sdk
        .pagination()
        .pagination_url_params(operations::PaginationURLParamsRequest::new(1))
        .server_url("not a URL")
        .pages();
    assert!(matches!(
        pages.next().await,
        Some(Err(openapi::Error::Validation(_)))
    ));
    assert!(pages.next().await.is_none());
}

#[tokio::test]
async fn response_metadata_distinguishes_created_and_no_content() {
    let (url, _) = serve(vec![
        Canned::json(201, r#""created""#),
        Canned::json(204, ""),
    ])
    .await;
    let sdk = Sdk::builder().build().unwrap();
    for expected in [
        openapi::reqwest::StatusCode::CREATED,
        openapi::reqwest::StatusCode::NO_CONTENT,
    ] {
        let response = sdk
            .response_bodies()
            .default_nullable_response()
            .server_url(&url)
            .send_with_response()
            .await
            .unwrap();
        assert_eq!(response.status, expected);
    }
}
