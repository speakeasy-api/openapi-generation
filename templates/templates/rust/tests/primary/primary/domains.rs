use crate::support::{Canned, request_body, request_header, request_line, serve};
use openapi::models::{operations, shared};
use openapi::types::{Base64Bytes, Date, DateTime, Decimal, DecimalString};
use openapi::{Nullable, Sdk};
use serde_json::json;
use std::collections::HashMap;

const PRECISE: &str = "9007199254740993.00000000001";
const DATE: &str = "2024-02-29";
const INSTANT: &str = "2024-02-29T12:34:56.123456789+05:30";

#[test]
fn optional_nullable_model_fields_round_trip_all_three_states() {
    type Record = shared::ObjectWithOptionalTrueNullableTrueField;
    let value = shared::ObjectWithOptionalTrueNullableTrueFieldMedicalRecord::new()
        .with_diagnosis("healthy");
    for (record, state, wire) in [
        (Record::new(1), Nullable::Undefined, json!({"id":1})),
        (
            Record::new(1).with_null_medical_record(),
            Nullable::Null,
            json!({"id":1,"medicalRecord":null}),
        ),
        (
            Record::new(1).with_medical_record(value.clone()),
            Nullable::Value(value),
            json!({"id":1,"medicalRecord":{"diagnosis":"healthy"}}),
        ),
    ] {
        assert_eq!(record.medical_record, state);
        assert_eq!(serde_json::to_value(&record).unwrap(), wire);
        assert_eq!(serde_json::from_value::<Record>(wire).unwrap(), record);
    }
}

#[tokio::test]
async fn exact_decimals_in_json_query_and_headers() {
    let amount: Decimal = PRECISE.parse().unwrap();
    let map = HashMap::from([("amount".to_owned(), amount.clone())]);
    let nested = format!(r#"{{"amount":{PRECISE}}}"#);
    let (url, requests) = serve(vec![
        Canned::json(200, &format!(r#"{{"data":"","json":{nested}}}"#)),
        Canned::json(204, ""),
        Canned::json(200, r#"{"headers":{}}"#),
        Canned::json(200, r#"{"data":"","json":["001.2500"]}"#),
    ])
    .await;
    let sdk = Sdk::builder().server_url(url).build().unwrap();
    let returned = sdk
        .request_bodies()
        .request_body_post_json_data_types_map_decimal(map.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(returned.json, map);

    sdk.generation()
        .decimal_param_with_default(operations::DecimalParamWithDefaultRequest::new(
            amount.clone(),
        ))
        .send()
        .await
        .unwrap();
    sdk.parameters()
        .optional_nullable_special_headers(operations::OptionalNullableSpecialHeadersRequest::new(
            operations::OptionalNullableSpecialHeadersRequestParams {
                bare_bigint_header: 5,
                bare_date_header: DATE.into(),
                bare_date_time_header: INSTANT.into(),
                bare_decimal_header: amount,
            },
        ))
        .send()
        .await
        .unwrap();

    let quoted = vec![DecimalString::from("001.2500")];
    let data = sdk
        .request_bodies()
        .request_body_post_json_data_types_array_decimal_str(quoted.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(data.json, quoted);

    let sent = requests.lock().unwrap();
    assert_eq!(request_body(&sent[0]), nested);
    assert!(request_line(&sent[1]).contains(&format!("decimalInput={PRECISE} ")));
    assert_eq!(
        request_header(&sent[2], "bare-decimal-header"),
        Some(PRECISE)
    );
    assert_eq!(request_header(&sent[2], "bare-date-header"), Some(DATE));
    assert_eq!(
        request_header(&sent[2], "bare-date-time-header"),
        Some(INSTANT)
    );
    assert_eq!(request_body(&sent[3]), r#"["001.2500"]"#);
}

#[test]
fn number_and_string_remain_distinct_in_an_untagged_union() {
    type Choice = operations::UnionBigIntStrDecimalRequestBody;
    let numeric: Choice = serde_json::from_str(PRECISE).unwrap();
    assert!(matches!(&numeric, Choice::Decimal(value) if value.to_string() == PRECISE));
    assert_eq!(serde_json::to_string(&numeric).unwrap(), PRECISE);
    let quoted = format!(r#""{PRECISE}""#);
    let string: Choice = serde_json::from_str(&quoted).unwrap();
    assert!(matches!(&string, Choice::Str(value) if value == PRECISE));
    assert_eq!(serde_json::to_string(&string).unwrap(), quoted);
}

#[tokio::test]
async fn binary_request_and_response_are_unencoded() {
    let (url, requests) = serve(vec![
        Canned::json(200, r#"{"data":"ok"}"#),
        Canned::json(200, "\0binary").header("content-type", "application/octet-stream"),
        Canned::json(200, "{}"),
        Canned::json(200, "{}"),
    ])
    .await;
    let sdk = Sdk::builder().server_url(url).build().unwrap();
    sdk.request_bodies()
        .request_body_put_bytes(b"\0binary".to_vec())
        .send()
        .await
        .unwrap();
    let received: openapi::types::Binary = sdk
        .response_bodies()
        .response_body_bytes_get(operations::ResponseBodyBytesGetRequest::new())
        .send()
        .await
        .unwrap();
    assert_eq!(received.as_ref(), b"\0binary");
    let owned: Vec<u8> = received.into();
    assert_eq!(owned, b"\0binary");
    for body in [None, Some(owned.into())] {
        sdk.request_bodies()
            .request_body_post_wildcard(body)
            .send()
            .await
            .unwrap();
    }
    let requests = requests.lock().unwrap();
    assert_eq!(request_body(&requests[0]), "\0binary");
    assert_eq!(request_body(&requests[2]), "");
    assert_eq!(request_body(&requests[3]), "\0binary");
}

#[test]
fn base64_and_dates_preserve_original_wire_text() {
    let record: shared::Base64InputFileModeShared =
        serde_json::from_value(json!({"dataByte":"AP8=","dataContentEncoding":"","dataPlain":""}))
            .unwrap();
    let encoded: &Base64Bytes = &record.data_byte;
    assert_eq!(encoded.as_str(), "AP8=");
    assert_eq!(serde_json::to_value(&record).unwrap()["dataByte"], "AP8=");
    let date: Date = serde_json::from_value(json!(DATE)).unwrap();
    let timestamp: DateTime = serde_json::from_value(json!(INSTANT)).unwrap();
    assert_eq!(serde_json::to_value(date).unwrap(), DATE);
    assert_eq!(serde_json::to_value(timestamp).unwrap(), INSTANT);
}

#[cfg(feature = "bytes")]
#[test]
fn base64_bytes_conversion_checks_encoding() {
    let bytes = bytes::Bytes::from_static(&[0, 255, 65]);
    let binary = openapi::types::Binary::from(bytes.clone());
    let returned: bytes::Bytes = binary.into();
    assert_eq!(returned.as_ptr(), bytes.as_ptr());
    let wire = Base64Bytes::from(bytes.clone());
    assert_eq!(wire.as_str(), "AP9B");
    assert_eq!(bytes::Bytes::try_from(&wire).unwrap(), bytes);
    assert!(bytes::Bytes::try_from(&Base64Bytes::from("bad%")).is_err());
}

#[cfg(feature = "chrono")]
#[test]
fn chrono_converts_calendar_dates_and_offsets() {
    let date = chrono::NaiveDate::try_from(&Date::from(DATE)).unwrap();
    assert_eq!(Date::from(date).as_str(), DATE);
    let timestamp = chrono::DateTime::try_from(&DateTime::from(INSTANT)).unwrap();
    assert_eq!(DateTime::from(timestamp).as_str(), INSTANT);
    assert!(chrono::NaiveDate::try_from(&Date::from("2023-02-29")).is_err());
}

#[cfg(feature = "jiff")]
#[test]
fn jiff_converts_calendar_dates_and_instants() {
    let date = jiff::civil::Date::try_from(&Date::from(DATE)).unwrap();
    assert_eq!(Date::from(date).as_str(), DATE);
    let timestamp = jiff::Timestamp::try_from(&DateTime::from(INSTANT)).unwrap();
    assert_eq!(
        jiff::Timestamp::try_from(&DateTime::from(timestamp)).unwrap(),
        timestamp
    );
    assert!(jiff::Timestamp::try_from(&DateTime::from("bad")).is_err());
}

#[cfg(feature = "time")]
#[test]
fn time_converts_dates_and_rfc3339_timestamps() {
    let date = time::Date::try_from(&Date::from(DATE)).unwrap();
    assert_eq!(Date::from(date).as_str(), DATE);
    let timestamp = time::OffsetDateTime::try_from(&DateTime::from(INSTANT)).unwrap();
    assert_eq!(DateTime::try_from(timestamp).unwrap().as_str(), INSTANT);
    assert!(time::Date::try_from(&Date::from("2023-02-29")).is_err());
}

#[cfg(feature = "rust_decimal")]
#[test]
fn decimal_conversions_preserve_precision_and_reject_unrepresentable_numbers() {
    type Native = rust_decimal::Decimal;
    let wire: Decimal = PRECISE.parse().unwrap();
    let value = Native::try_from(&wire).unwrap();
    assert_eq!(Decimal::from(value), wire);
    assert_eq!(
        Native::try_from(&DecimalString::from(value)).unwrap(),
        value
    );
    assert_eq!(
        Native::try_from(&DecimalString::from("1.25e2"))
            .unwrap()
            .to_string(),
        "125"
    );
    for text in [
        "1e-100",
        "1.00000000000000000000000000001",
        "1.00000000000000000000000000001e0",
    ] {
        assert!(
            Native::try_from(&text.parse::<Decimal>().unwrap()).is_err(),
            "{text}"
        );
    }
}
