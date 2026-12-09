use crate::support::{httpbin_url, record_test};
use openapi::models::operations;
use openapi::Sdk;

#[tokio::test]
async fn globals_query_parameter_get_uses_global() {
    record_test("globals-query-parameter-get-uses-global");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .global_query_param("test")
        .build()
        .unwrap();

    let res = sdk
        .globals()
        .globals_query_parameter_get(operations::GlobalsQueryParameterGetRequest::new())
        .send()
        .await
        .unwrap();
    assert_eq!(res.args.global_query_param, "test");
}

#[tokio::test]
async fn globals_query_parameter_get_uses_local() {
    record_test("globals-query-parameter-get-uses-local");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .global_query_param("test")
        .build()
        .unwrap();

    let res = sdk
        .globals()
        .globals_query_parameter_get(
            operations::GlobalsQueryParameterGetRequest::new().with_global_query_param("local"),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(res.args.global_query_param, "local");
}

#[tokio::test]
async fn globals_path_parameter_get_uses_global() {
    record_test("globals-path-parameter-get-uses-global");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .global_path_param(1)
        .build()
        .unwrap();

    let res = sdk
        .globals()
        .global_path_parameter_get(operations::GlobalPathParameterGetRequest::new())
        .send()
        .await
        .unwrap();
    assert_eq!(res.url, format!("{}/anything/globals/pathParameter/1", httpbin_url()));
}

#[tokio::test]
async fn globals_path_parameter_get_uses_local() {
    record_test("globals-path-parameter-get-uses-local");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .global_path_param(1)
        .build()
        .unwrap();

    let res = sdk
        .globals()
        .global_path_parameter_get(
            operations::GlobalPathParameterGetRequest::new().with_global_path_param(2),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(res.url, format!("{}/anything/globals/pathParameter/2", httpbin_url()));
}

#[tokio::test]
async fn globals_header_get_uses_global() {
    record_test("globals-header-get-uses-global");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .global_header_param(true)
        .build()
        .unwrap();

    let res = sdk
        .globals()
        .globals_header_get(operations::GlobalsHeaderGetRequest::new())
        .send()
        .await
        .unwrap();
    assert_eq!(res.headers.unwrap()["Globalheaderparam"], "true");
}

#[tokio::test]
async fn globals_header_get_uses_local() {
    record_test("globals-header-get-uses-local");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .global_header_param(true)
        .build()
        .unwrap();

    let res = sdk
        .globals()
        .globals_header_get(operations::GlobalsHeaderGetRequest::new().with_global_header_param(false))
        .send()
        .await
        .unwrap();
    assert_eq!(res.headers.unwrap()["Globalheaderparam"], "false");
}
