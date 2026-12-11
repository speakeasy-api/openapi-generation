use openapi::models::{operations, shared};
use serde_json::json;

#[test]
fn unique_union_members_convert_to_their_wire_variants() {
    use operations::PrimitiveTypeOneOfPostRequestBody as Primitive;

    for (union, expected) in [
        (Primitive::from("value".to_owned()), json!("value")),
        (Primitive::from(42_i64), json!(42)),
        (Primitive::from(4.5_f64), json!(4.5)),
        (Primitive::from(false), json!(false)),
    ] {
        assert_eq!(serde_json::to_value(union).unwrap(), expected);
    }

    let body = operations::ErrorType1RequestBody::new("example");
    let union: operations::ErrorUnionPostRequestBody = body.into();
    assert!(
        matches!(union, operations::ErrorUnionPostRequestBody::ErrorType1RequestBody(ref b) if b.error == "example")
    );
    assert_eq!(
        serde_json::to_value(union).unwrap(),
        json!({"error": "example"})
    );
}

#[test]
fn recursive_union_accepts_an_owned_or_already_boxed_member() {
    let object =
        shared::SelfRecursiveObjectField::new(shared::SelfRecursiveObjectFieldType::Object);
    let owned: shared::SelfRecursiveFieldMap = object.clone().into();
    let boxed: shared::SelfRecursiveFieldMap = Box::new(object).into();
    assert_eq!(owned, boxed);
    assert!(matches!(
        owned,
        shared::SelfRecursiveFieldMap::SelfRecursiveObjectField(_)
    ));
    assert_eq!(
        serde_json::to_value(owned).unwrap(),
        json!({"type": "object"})
    );
}

#[test]
fn named_fields_construct_an_ambiguous_pair_and_values_retain_their_types() {
    let request = operations::BasicAuthRequest::new(operations::BasicAuthRequestParams {
        user: "user".into(),
        passwd: "password".into(),
    });
    assert_eq!(request.user, "user");
    assert_eq!(request.passwd, "password");

    let new: fn(i64) -> operations::StatusGetErrorRequest = operations::StatusGetErrorRequest::new;
    assert_eq!(new(409).status_code, 409);
}

#[test]
fn shortened_union_variants_preserve_the_discriminator_and_payload_type() {
    let text = shared::CrossRefUnionAText::new(shared::CrossRefUnionATextParams {
        label: "sample".into(),
        r#type: "text".into(),
    });
    let union: shared::CrossRefUnionA = text.clone().into();
    assert!(matches!(&union, shared::CrossRefUnionA::Text(t) if *t == text));
    let wire = serde_json::to_value(&union).unwrap();
    assert_eq!(wire, json!({"label": "sample", "type": "text"}));
    assert_eq!(
        serde_json::from_value::<shared::CrossRefUnionA>(wire).unwrap(),
        union
    );
}
