use crate::support::{httpbin_url, record_test};
use openapi::errors::ErrorData;
use openapi::models::operations;
use openapi::{Error, SDK};

#[tokio::test]
async fn errors_status_get_error_default_error_codes() {
    record_test("errors-status-get-error-default-error-codes");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    for status in [400, 500, 404, 503] {
        let err = sdk
            .errors()
            .status_get_error(operations::StatusGetErrorRequest::new(status))
            .send()
            .await
            .unwrap_err();
        assert!(matches!(&err, Error::Api(e) if i64::from(e.status) == status), "{err:?}");
    }
}

#[tokio::test]
async fn errors_status_get_error_300_non_error() {
    record_test("errors-status-get-error300-non-error");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    sdk.errors()
        .status_get_error(operations::StatusGetErrorRequest::new(300))
        .send()
        .await
        .unwrap();
}

#[tokio::test]
async fn errors_connection_error() {
    record_test("errors-connection-error");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let err = sdk.errors().connection_error_get().send().await.unwrap_err();
    assert!(matches!(&err, Error::Transport(e) if e.is_connect()), "{err:?}");
    assert_eq!(err.to_string(), "connection failed");
    let source = std::error::Error::source(&err).expect("a transport error has a source");
    assert_ne!(source.to_string(), err.to_string());
}

#[tokio::test]
async fn errors_union_of_errors() {
    record_test("errors-union-of-errors");

    let sdk = SDK::builder().server_url(httpbin_url()).build().unwrap();

    let err = sdk
        .errors()
        .error_union_post(operations::ErrorUnionPostRequestBody::ErrorType1RequestBody(
            operations::ErrorType1RequestBody::new("Error1"),
        ))
        .send()
        .await
        .unwrap_err();
    let Error::Api(api) = err else {
        panic!("{err:?}");
    };
    assert!(
        matches!(
            &api.data,
            Some(ErrorData::ErrorUnionPostResponseBody(
                operations::ErrorUnionPostResponseBody::ErrorType1(body)
            )) if body.error == "Error1"
        ),
        "{api:?}"
    );

    let err = sdk
        .errors()
        .error_union_post(operations::ErrorUnionPostRequestBody::ErrorType2RequestBody(
            operations::ErrorType2RequestBody::new()
                .with_error_type2_message(operations::ErrorType2Message::new("Error2")),
        ))
        .send()
        .await
        .unwrap_err();
    let Error::Api(api) = err else {
        panic!("{err:?}");
    };
    assert!(
        matches!(
            &api.data,
            Some(ErrorData::ErrorUnionPostResponseBody(
                operations::ErrorUnionPostResponseBody::ErrorType2(body)
            )) if body.error.message == "Error2"
        ),
        "{api:?}"
    );
}
