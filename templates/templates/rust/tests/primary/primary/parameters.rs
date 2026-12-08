use crate::support::{record_test, request_header, request_line, serve, Canned};
use openapi::models::{operations, shared};
use openapi::SDK;
use std::collections::HashMap;

#[tokio::test]
async fn simple_path_and_header_maps_honor_explode() {
    record_test("parameters-simple-path-parameter-maps");
    record_test("parameters-header-params-map");
    let (url, requests) = serve(vec![
        Canned::json(200, r#"{"url":"test"}"#),
        Canned::json(
            200,
            r#"{"headers":{"X-Header-Map":"","X-Header-Map-Explode":""}}"#,
        ),
    ])
    .await;
    let sdk = SDK::builder().server_url(url).build().unwrap();
    let fields = HashMap::from([
        ("a".to_owned(), "one".to_owned()),
        ("b".to_owned(), "two".to_owned()),
    ]);
    let integers = HashMap::from([("a/b".to_owned(), 1), ("b=c".to_owned(), 2)]);
    sdk.parameters()
        .simple_path_parameter_maps(operations::SimplePathParameterMapsRequest::new(
            fields.clone(),
            integers,
        ))
        .send()
        .await
        .unwrap();
    sdk.parameters()
        .header_params_map(operations::HeaderParamsMapRequest::new(
            fields.clone(),
            fields,
        ))
        .send()
        .await
        .unwrap();

    let requests = requests.lock().unwrap();
    assert_eq!(
        request_line(&requests[0]),
        "GET /anything/pathParams/map/a,one,b,two/mapExploded/a%2Fb=1,b%3Dc=2 HTTP/1.1"
    );
    assert_eq!(
        request_header(&requests[1], "x-header-map"),
        Some("a,one,b,two")
    );
    assert_eq!(
        request_header(&requests[1], "x-header-map-explode"),
        Some("a=one,b=two")
    );
}

#[tokio::test]
async fn json_path_parameter_is_one_encoded_json_value() {
    record_test("parameters-path-parameter-json");
    let (url, requests) = serve(vec![Canned::json(200, r#"{"url":"test"}"#)]).await;
    let sdk = SDK::builder().server_url(url).build().unwrap();
    let object = shared::SimpleObject::new(
        "any",
        true,
        "2020-01-01",
        "2020-01-01T00:00:00Z",
        shared::Enum::One,
        1.0,
        1,
        1,
        shared::Int32Enum::FiftyFive,
        shared::IntEnum::First,
        1.0,
        "a/b",
    );
    let expected = serde_json::to_value(&object).unwrap();
    sdk.parameters()
        .path_parameter_json(operations::PathParameterJsonRequest::new(object))
        .send()
        .await
        .unwrap();

    let requests = requests.lock().unwrap();
    let target = request_line(&requests[0])
        .split_whitespace()
        .nth(1)
        .unwrap();
    let encoded = target.strip_prefix("/anything/pathParams/json/").unwrap();
    assert!(!encoded.contains('/'));
    // Decode the escaped component using the URL parser already used by reqwest.
    let mut query = openapi::reqwest::Url::parse("http://localhost").unwrap();
    query.set_query(Some(&format!("value={encoded}")));
    let decoded = query.query_pairs().next().unwrap().1.into_owned();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&decoded).unwrap(),
        expected
    );
}
