use crate::support::{httpbin_url, record_test, unique_id};
use openapi::models::operations;
use openapi::retries::RetryConfig;
use openapi::{Error, Sdk};
use std::time::Duration;

#[tokio::test]
async fn retry_after_date_respects_the_retry_budget() {
    use crate::support::{Canned, serve};
    let (url, requests) = serve(vec![
        Canned::json(503, "{}").header("retry-after", "Fri, 31 Dec 9999 23:59:59 GMT"),
        Canned::json(200, r#"{"retries":1}"#),
    ])
    .await;
    let sdk = Sdk::builder().build().unwrap();
    let result = sdk
        .retries()
        .retries_get(operations::RetriesGetRequest::new(unique_id()))
        .server_url(url)
        .retry_config(retry_config(0, 0, 5000))
        .send()
        .await;
    assert!(matches!(result, Err(Error::Api(e)) if e.status == 503));
    assert_eq!(requests.lock().unwrap().len(), 1);
}

fn retry_config(initial_ms: u64, max_ms: u64, max_elapsed_ms: u64) -> RetryConfig {
    RetryConfig::default()
        .with_initial_interval(Duration::from_millis(initial_ms))
        .with_max_interval(Duration::from_millis(max_ms))
        .with_exponent(1.1)
        .with_max_elapsed_time(Duration::from_millis(max_elapsed_ms))
        .with_retry_connection_errors(false)
}

#[tokio::test]
async fn retries_succeeds() {
    record_test("retries-succeeds");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let res = sdk
        .retries()
        .retries_get(operations::RetriesGetRequest::new(unique_id()))
        .send()
        .await
        .unwrap();
    assert_eq!(res.retries, 3);
}

#[tokio::test]
async fn retries_succeeds_with_body() {
    record_test("retries-succeeds-with-body");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let res = sdk
        .retries()
        .retries_post(
            operations::RetriesPostRequest::new(unique_id())
                .with_request_body(operations::RetriesPostRequestBody::new("one")),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(res.retries, 3);
}

#[tokio::test]
async fn retries_request_timeout() {
    record_test("retries-request-timeout");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .timeout(Duration::from_millis(1))
        .build()
        .unwrap();

    let err = sdk
        .retries()
        .retries_get(operations::RetriesGetRequest::new(unique_id()))
        .send()
        .await
        .unwrap_err();
    assert!(
        matches!(&err, Error::Transport(e) if e.is_timeout())
            || matches!(&err, Error::Api(e) if e.status == 503),
        "{err:?}"
    );
}

#[tokio::test]
async fn retries_timeout() {
    record_test("retries-timeout");

    let sdk = Sdk::builder().server_url(httpbin_url()).build().unwrap();

    let err = sdk
        .retries()
        .retries_get(
            operations::RetriesGetRequest::new(unique_id()).with_num_retries(1_000_000_000),
        )
        .retry_config(retry_config(1, 50, 100))
        .send()
        .await
        .unwrap_err();
    assert!(matches!(&err, Error::Api(e) if e.status == 503), "{err:?}");
}

#[tokio::test]
async fn retries_global_config_disable() {
    record_test("retries-global-config-disable");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .disable_retries()
        .build()
        .unwrap();

    let err = sdk
        .retries()
        .retries_get(operations::RetriesGetRequest::new(unique_id()).with_num_retries(2))
        .send()
        .await
        .unwrap_err();
    assert!(matches!(&err, Error::Api(e) if e.status == 503), "{err:?}");
}

#[tokio::test]
async fn retries_global_config_success() {
    record_test("retries-global-config-success");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .retry_config(retry_config(1, 50, 1000))
        .build()
        .unwrap();

    let res = sdk
        .retries()
        .retries_get(operations::RetriesGetRequest::new(unique_id()).with_num_retries(20))
        .send()
        .await
        .unwrap();
    assert_eq!(res.retries, 20);
}

#[tokio::test]
async fn retries_global_config_timeout() {
    record_test("retries-global-config-timeout");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .retry_config(retry_config(1, 50, 100))
        .build()
        .unwrap();

    let err = sdk
        .retries()
        .retries_get(operations::RetriesGetRequest::new(unique_id()).with_num_retries(30))
        .send()
        .await
        .unwrap_err();
    assert!(matches!(&err, Error::Api(e) if e.status == 503), "{err:?}");
}

#[tokio::test]
async fn retries_header() {
    record_test("retries-header");

    let sdk = Sdk::builder()
        .server_url(httpbin_url())
        .retry_config(retry_config(5000, 10000, 10000))
        .build()
        .unwrap();

    let res = sdk
        .retries()
        .retries_after(
            operations::RetriesAfterRequest::new(unique_id())
                .with_num_retries(3)
                .with_retry_after_val(1),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(res.retries, 3);
}

#[tokio::test]
async fn retries_only_the_statuses_selected_by_the_builder() {
    use crate::support::{Canned, serve};
    let (url, requests) = serve(vec![
        Canned::json(429, "{}"),
        Canned::json(200, r#"{"retries":1}"#),
        Canned::json(503, "{}"),
    ])
    .await;
    let sdk = Sdk::builder().build().unwrap();
    let config = retry_config(0, 0, 1000).with_status_codes(vec!["429".into()]);
    let call = || {
        sdk.retries()
            .retries_get(operations::RetriesGetRequest::new(unique_id()))
            .server_url(&url)
            .retry_config(config.clone())
    };
    assert_eq!(call().send().await.unwrap().retries, 1);
    assert_eq!(call().send().await.unwrap_err().status(), Some(503));
    assert_eq!(requests.lock().unwrap().len(), 3);
}
