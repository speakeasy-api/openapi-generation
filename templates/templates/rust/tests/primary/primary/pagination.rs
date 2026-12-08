use crate::support::{httpbin_url, record_test};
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
