use crate::support::{Canned, httpbin_url, record_test, serve};
use openapi::errors::ErrorData;
use openapi::models::operations;
use openapi::{Error, Sdk};

#[tokio::test]
async fn errors_status_get_error_default_error_codes() {
    record_test("errors-status-get-error-default-error-codes");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    for status in [400, 500, 404, 503] {
        let err = sdk
            .errors()
            .status_get_error(operations::StatusGetErrorRequest::new(status))
            .send()
            .await
            .unwrap_err();
        assert_eq!(err.status().map(i64::from), Some(status));
        assert_eq!(i64::from(err.api().unwrap().status), status);
        assert!(!err.is_timeout());
    }
}

#[tokio::test]
async fn errors_status_get_error_300_non_error() {
    record_test("errors-status-get-error300-non-error");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    sdk.errors()
        .status_get_error(operations::StatusGetErrorRequest::new(300))
        .send()
        .await
        .unwrap();
}

#[tokio::test]
async fn errors_connection_error() {
    record_test("errors-connection-error");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let err = sdk
        .errors()
        .connection_error_get()
        .send()
        .await
        .unwrap_err();
    assert!(
        matches!(&err, Error::Transport(e) if e.is_connect()),
        "{err:?}"
    );
    assert_eq!(err.status(), None);
    assert!(err.api().is_none());
    assert!(!err.is_timeout());
    assert_eq!(err.to_string(), "connection failed");
    let source = std::error::Error::source(&err).expect("a transport error has a source");
    assert_ne!(source.to_string(), err.to_string());
}

#[tokio::test]
async fn errors_union_of_errors() {
    record_test("errors-union-of-errors");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let err = sdk
        .errors()
        .error_union_post(
            operations::ErrorUnionPostRequestBody::ErrorType1RequestBody(
                operations::ErrorType1RequestBody::new("Error1"),
            ),
        )
        .send()
        .await
        .unwrap_err();
    let Error::Api(api) = err else {
        panic!("{err:?}");
    };
    assert!(
        matches!(
            &api.data,
            Some(ErrorData::ErrorUnionPostResponseBody(model))
                if matches!(model.as_ref(), operations::ErrorUnionPostResponseBody::ErrorType1(body) if body.error == "Error1")
        ),
        "{api:?}"
    );

    let err = sdk
        .errors()
        .error_union_post(
            operations::ErrorUnionPostRequestBody::ErrorType2RequestBody(
                operations::ErrorType2RequestBody::new()
                    .with_error_type2_message(operations::ErrorType2Message::new("Error2")),
            ),
        )
        .send()
        .await
        .unwrap_err();
    let Error::Api(api) = err else {
        panic!("{err:?}");
    };
    assert!(
        matches!(
            &api.data,
            Some(ErrorData::ErrorUnionPostResponseBody(model))
                if matches!(model.as_ref(), operations::ErrorUnionPostResponseBody::ErrorType2(body) if body.error.message == "Error2")
        ),
        "{api:?}"
    );
}

#[tokio::test]
async fn exposes_error_status_for_malformed_and_undocumented_responses() {
    let (url, _) = serve(vec![
        Canned::json(200, "{"),
        Canned::json(200, "unknown").header("content-type", "application/octet-stream"),
        Canned::json(429, "{}").header("retry-after", "4"),
    ])
    .await;
    let sdk = Sdk::builder().build().unwrap();
    let call = || {
        sdk.response_bodies()
            .response_body_optional_get()
            .server_url(&url)
            .disable_retries()
    };
    let decode = call().send().await.unwrap_err();
    assert!(matches!(decode, Error::Decode { .. }));
    assert_eq!(decode.status(), Some(200));
    assert!(decode.api().is_none());
    let unexpected = call().send().await.unwrap_err();
    assert!(matches!(unexpected, Error::UnexpectedResponse { .. }));
    assert_eq!(unexpected.status(), Some(200));
    assert!(unexpected.api().is_none());
    let rate_limit = call().send().await.unwrap_err();
    assert_eq!(rate_limit.status(), Some(429));
    assert_eq!(rate_limit.api().unwrap().header("Retry-After"), Some("4"));
}

#[tokio::test]
async fn reports_transport_timeouts_without_an_http_status() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let sdk = Sdk::builder().build().unwrap();
    let err = sdk
        .response_bodies()
        .response_body_optional_get()
        .server_url(format!("http://{}", listener.local_addr().unwrap()))
        .timeout(std::time::Duration::from_millis(50))
        .disable_retries()
        .send()
        .await
        .unwrap_err();
    assert!(err.is_timeout(), "{err:?}");
    assert_eq!(err.status(), None);
    assert!(err.api().is_none());
}

#[test]
fn documented_error_data_stays_small_as_models_grow() {
    assert!(std::mem::size_of::<ErrorData>() <= 2 * std::mem::size_of::<usize>());
}
