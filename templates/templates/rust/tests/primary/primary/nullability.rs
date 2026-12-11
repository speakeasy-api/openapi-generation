use crate::support::{Canned, record_test, request_body, request_header, serve};
use openapi::Sdk;
use openapi::models::operations::NullableBodyWithRequiredParamRequest;
use openapi::models::shared::{SmartUnionNullableArrayItem, SmartUnionNullableMapItem};
use serde_json::json;

#[test]
fn required_nullable_property_requires_its_key() {
    use openapi::models::shared::ObjectWithOptionalFalseNullableTrueField as Record;

    assert!(serde_json::from_value::<Record>(json!({"id": 1})).is_err());
    for value in [json!(null), json!({"diagnosis": "healthy"})] {
        let wire = json!({"id": 1, "medicalRecord": value});
        let record: Record = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(serde_json::to_value(record).unwrap(), wire);
    }
}

#[tokio::test]
async fn required_nullable_json_body() {
    record_test("request-bodies-post-nullable-required-string-body");
    let (url, log) = serve(vec![
        Canned::json(200, r#"{"data":"null"}"#),
        Canned::json(200, r#"{"url":"test","json":null}"#),
    ])
    .await;
    let sdk = Sdk::builder().server_url(url).build().unwrap();
    sdk.request_bodies()
        .request_body_post_nullable_required_string_body(None)
        .send()
        .await
        .unwrap();
    sdk.flattening()
        .nullable_body_with_required_param(NullableBodyWithRequiredParamRequest::new(None, "id"))
        .send()
        .await
        .unwrap();

    for request in log.lock().unwrap().iter() {
        assert_eq!(request_body(request), "null");
        assert_eq!(
            request_header(request, "content-type"),
            Some("application/json")
        );
    }
}

#[tokio::test]
async fn optional_nullable_json_body() {
    record_test("request-bodies-post-nullable-not-required-string-body");
    let (url, log) = serve(
        (0..3)
            .map(|_| Canned::json(200, r#"{"data":""}"#))
            .collect(),
    )
    .await;
    let sdk = Sdk::builder().server_url(url).build().unwrap();
    for body in [
        openapi::Nullable::Undefined,
        openapi::Nullable::Null,
        openapi::Nullable::Value("value".to_owned()),
    ] {
        sdk.request_bodies()
            .request_body_post_nullable_not_required_string_body(body)
            .send()
            .await
            .unwrap();
    }
    let requests = log.lock().unwrap();
    assert_eq!(request_header(&requests[0], "content-type"), None);
    assert_eq!(request_body(&requests[0]), "");
    assert_eq!(request_body(&requests[1]), "null");
    assert_eq!(request_body(&requests[2]), r#""value""#);
}

#[test]
fn smart_union_nullable_collection_item() {
    record_test("smart-union-nullable-collection-item");
    let array = json!({"items": ["value", null]});
    let model: SmartUnionNullableArrayItem = serde_json::from_value(array.clone()).unwrap();
    assert!(matches!(
        model,
        SmartUnionNullableArrayItem::SmartUnionArrayWithNullableItems(_)
    ));
    assert_eq!(serde_json::to_value(model).unwrap(), array);

    let map = json!({"entries": {"a": "value", "b": null}});
    let model: SmartUnionNullableMapItem = serde_json::from_value(map.clone()).unwrap();
    assert!(matches!(
        model,
        SmartUnionNullableMapItem::SmartUnionMapWithNullableValues(_)
    ));
    assert_eq!(serde_json::to_value(model).unwrap(), map);
}
