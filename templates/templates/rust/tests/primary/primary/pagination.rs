use crate::support::{httpbin_url, record_test, request_line, serve, Canned};
use openapi::models::{operations, shared};
use openapi::SDK;

#[tokio::test]
async fn pagination_limit_offset_page_params() {
    record_test("pagination-limit-offset-page-params");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let mut pages = sdk
        .pagination()
        .pagination_limit_offset_page_params(operations::PaginationLimitOffsetPageParamsRequest::new(1))
        .pages()
        .unwrap();

    assert_eq!(pages.next_page().await.unwrap().unwrap().result_array.len(), 20);
    assert_eq!(pages.next_page().await.unwrap().unwrap().result_array.len(), 0);
    assert!(pages.next_page().await.unwrap().is_none());
}

#[tokio::test]
async fn pagination_limit_offset_page_body() {
    record_test("pagination-limit-offset-page-body");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let mut pages = sdk
        .pagination()
        .pagination_limit_offset_page_body(shared::LimitOffsetConfig::new().with_page(1).with_limit(15))
        .pages()
        .unwrap();

    assert_eq!(pages.next_page().await.unwrap().unwrap().result_array.len(), 15);
    assert!(pages.next_page().await.unwrap().unwrap().result_array.len() < 15);
    assert!(pages.next_page().await.unwrap().is_none());
}

#[tokio::test]
async fn pagination_limit_offset_offset_params() {
    record_test("pagination-limit-offset-offset-params");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let mut pages = sdk
        .pagination()
        .pagination_limit_offset_offset_params(
            operations::PaginationLimitOffsetOffsetParamsRequest::new()
                .with_limit(15)
                .with_offset(0),
        )
        .pages()
        .unwrap();

    assert_eq!(pages.next_page().await.unwrap().unwrap().result_array.len(), 15);
    assert_eq!(pages.next_page().await.unwrap().unwrap().result_array.len(), 5);
    assert!(pages.next_page().await.unwrap().is_none());
}

#[tokio::test]
async fn pagination_limit_offset_offset_body() {
    record_test("pagination-limit-offset-offset-body");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let mut pages = sdk
        .pagination()
        .pagination_limit_offset_offset_body(shared::LimitOffsetConfig::new().with_offset(0).with_limit(15))
        .pages()
        .unwrap();

    assert_eq!(pages.next_page().await.unwrap().unwrap().result_array.len(), 15);
    assert!(pages.next_page().await.unwrap().unwrap().result_array.len() < 15);
    assert!(pages.next_page().await.unwrap().is_none());
}

#[tokio::test]
async fn pagination_url() {
    record_test("pagination-url");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    for request in [
        operations::PaginationURLParamsRequest::new(3),
        operations::PaginationURLParamsRequest::new(3).with_is_reference_path("true"),
    ] {
        let mut pages = sdk.pagination().pagination_url_params(request).pages().unwrap();

        assert_eq!(pages.next_page().await.unwrap().unwrap().result_array.len(), 9);
        assert_eq!(pages.next_page().await.unwrap().unwrap().result_array.len(), 6);
        assert_eq!(pages.next_page().await.unwrap().unwrap().result_array.len(), 3);
        assert!(pages.next_page().await.unwrap().is_none());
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
    let sdk = SDK::builder().build().unwrap();
    let mut pages = sdk
        .pagination()
        .pagination_url_params(operations::PaginationURLParamsRequest::new(3))
        .server_url(base)
        .disable_retries()
        .pages()
        .unwrap();

    assert_eq!(pages.next_page().await.unwrap().unwrap().result_array, [1]);
    assert!(matches!(pages.next_page().await, Err(openapi::Error::Api(e)) if e.status == 503));
    assert_eq!(pages.next_page().await.unwrap().unwrap().result_array, [2]);
    assert_eq!(pages.next_page().await.unwrap().unwrap().result_array, [3]);
    assert!(pages.next_page().await.unwrap().is_none());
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
