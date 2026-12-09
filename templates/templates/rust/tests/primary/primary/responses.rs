use crate::support::{Canned, record_test, request_header, serve};
use openapi::models::operations::{
    FlattenedEnvelopeUnionPaginationResponseRequest,
    FlattenedEnvelopeUnionPaginationResponseResponse as PageResponse,
    ResponseBodyOptionalGetResponse,
};
use openapi::{Error, Sdk};

#[tokio::test]
async fn default_json_response_preserves_null_and_yields_to_explicit_status() {
    let (url, _) = serve(vec![
        Canned::json(201, r#""created""#),
        Canned::json(200, "null"),
        Canned::json(204, ""),
        Canned::json(400, r#""invalid""#),
    ])
    .await;
    let sdk = Sdk::builder().build().unwrap();
    let call = || {
        sdk.response_bodies()
            .default_nullable_response()
            .server_url(&url)
    };
    assert_eq!(
        call().send().await.unwrap(),
        openapi::Nullable::Value("created".into())
    );
    assert_eq!(call().send().await.unwrap(), openapi::Nullable::Null);
    assert_eq!(call().send().await.unwrap(), openapi::Nullable::Undefined);
    assert!(matches!(call().send().await, Err(Error::Api(e)) if e.status == 400));
}

#[tokio::test]
async fn decodes_the_documented_body_for_each_success_status() {
    let (url, _) = serve(vec![
        Canned::json(200, r#"{"numPages":1,"resultArray":["last"]}"#),
        Canned::json(201, r#"{"message":"created"}"#),
    ])
    .await;
    let sdk = Sdk::builder().build().unwrap();
    let call = || {
        sdk.response_bodies()
            .flattened_envelope_union_pagination_response(
                FlattenedEnvelopeUnionPaginationResponseRequest::new(),
            )
            .server_url(&url)
    };

    assert!(
        matches!(call().send().await.unwrap(), PageResponse::Status200(page) if page.result_array == ["last"])
    );
    assert!(
        matches!(call().send().await.unwrap(), PageResponse::Status201(body) if body.message == "created")
    );
}

#[tokio::test]
async fn decodes_the_content_type_returned_by_the_server() {
    record_test("response-bodies-accept-header-default");
    record_test("response-bodies-accept-header-override");
    let (url, requests) = serve(vec![
        Canned::json(200, r#"{"type":"obj1","value":"JSON"}"#),
        Canned::json(200, "Success").header("content-type", "text/plain; charset=UTF-8"),
        Canned::json(200, "unknown").header("content-type", "application/octet-stream"),
    ])
    .await;
    let sdk = Sdk::builder().build().unwrap();
    let call = || {
        sdk.response_bodies()
            .response_body_optional_get()
            .server_url(&url)
    };

    assert!(
        matches!(call().send().await.unwrap(), ResponseBodyOptionalGetResponse::Status200ApplicationJson(body) if body.value == "JSON")
    );
    let text = call().header("Accept", "text/plain").send().await.unwrap();
    assert!(
        matches!(text, ResponseBodyOptionalGetResponse::Status200TextPlain(body) if body == "Success")
    );
    assert!(matches!(
        call().send().await,
        Err(Error::UnexpectedResponse { status: 200, .. })
    ));
    let requests = requests.lock().unwrap();
    assert_eq!(
        request_header(&requests[0], "accept"),
        Some("application/json, text/plain")
    );
    assert_eq!(request_header(&requests[1], "accept"), Some("text/plain"));
}
