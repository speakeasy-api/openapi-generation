#![allow(dead_code)]

use crate::errors::Error;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

fn scalar(value: Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(s) => Some(s),
        Value::Bool(b) => Some(b.to_string()),
        Value::Number(n) => Some(n.to_string()),
        other => Some(other.to_string()),
    }
}

fn values(value: Value) -> Vec<String> {
    match value {
        Value::Array(items) => items.into_iter().filter_map(scalar).collect(),
        Value::Object(fields) => fields
            .into_iter()
            .flat_map(|(name, field)| scalar(field).map(|value| [name, value]))
            .flatten()
            .collect(),
        other => scalar(other).into_iter().collect(),
    }
}

fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn simple_values(value: Value, explode: bool, encode: impl Fn(String) -> String) -> Vec<String> {
    match (explode, value) {
        (true, Value::Object(fields)) => fields
            .into_iter()
            .filter_map(|(key, value)| {
                scalar(value).map(|v| format!("{}={}", encode(key), encode(v)))
            })
            .collect(),
        (_, value) => values(value).into_iter().map(encode).collect(),
    }
}

pub(crate) fn path_value<T: Serialize>(
    name: &str,
    value: &T,
    explode: bool,
) -> Result<String, Error> {
    let json = serde_json::to_value(value).map_err(Error::Serialize)?;
    let rendered = simple_values(json, explode, |v| percent_encode(&v)).join(",");

    if rendered.is_empty() || rendered == "." || rendered == ".." {
        return Err(Error::Validation(format!(
            "path parameter {name:?} must not be empty or a relative path segment"
        )));
    }

    Ok(rendered)
}

pub(crate) fn json_path_value<T: Serialize>(value: &T) -> Result<String, Error> {
    serde_json::to_string(value)
        .map(|json| percent_encode(&json))
        .map_err(Error::Serialize)
}

pub(crate) fn push_query<T: Serialize>(
    query: &mut Vec<(String, String)>,
    name: &str,
    value: &T,
    explode: bool,
) -> Result<(), Error> {
    let json = serde_json::to_value(value).map_err(Error::Serialize)?;
    if explode {
        if let Value::Object(fields) = json {
            for (field, value) in fields {
                if let Some(value) = scalar(value) {
                    query.push((field, value));
                }
            }
            return Ok(());
        }
    }
    let values = values(json);
    if values.is_empty() {
        return Ok(());
    }
    if explode {
        query.extend(values.into_iter().map(|v| (name.to_string(), v)));
    } else {
        query.push((name.to_string(), values.join(",")));
    }
    Ok(())
}

pub(crate) fn push_delimited<T: Serialize>(
    query: &mut Vec<(String, String)>,
    name: &str,
    value: &T,
    delimiter: &str,
) -> Result<(), Error> {
    let values = values(serde_json::to_value(value).map_err(Error::Serialize)?);
    if !values.is_empty() {
        query.push((name.to_string(), values.join(delimiter)));
    }
    Ok(())
}

pub(crate) fn header_value<T: Serialize>(
    value: &T,
    explode: bool,
) -> Result<Option<String>, Error> {
    let json = serde_json::to_value(value).map_err(Error::Serialize)?;
    let values = simple_values(json, explode, std::convert::identity);
    Ok(if values.is_empty() {
        None
    } else {
        Some(values.join(","))
    })
}

pub(crate) fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

pub(crate) fn bearer_token(value: &str) -> &str {
    match value.get(..7) {
        Some(prefix) if prefix.eq_ignore_ascii_case("bearer ") => &value[7..],
        _ => value,
    }
}

fn push_deep(query: &mut Vec<(String, String)>, key: String, value: Value) {
    match value {
        Value::Object(fields) => {
            for (name, field) in fields {
                push_deep(query, format!("{key}[{name}]"), field);
            }
        }
        Value::Array(items) => {
            for item in items {
                push_deep(query, format!("{key}[]"), item);
            }
        }
        other => {
            if let Some(value) = scalar(other) {
                query.push((key, value));
            }
        }
    }
}

pub(crate) fn push_deep_object<T: Serialize>(
    query: &mut Vec<(String, String)>,
    name: &str,
    value: &T,
) -> Result<(), Error> {
    push_deep(
        query,
        name.to_string(),
        serde_json::to_value(value).map_err(Error::Serialize)?,
    );
    Ok(())
}

pub(crate) fn push_form_json<T: Serialize>(
    form: &mut Vec<(String, String)>,
    name: &str,
    value: &T,
) -> Result<(), Error> {
    let json = serde_json::to_value(value).map_err(Error::Serialize)?;
    if !json.is_null() {
        form.push((name.to_string(), json.to_string()));
    }
    Ok(())
}

pub(crate) fn form_body(form: &[(String, String)]) -> String {
    form.iter()
        .map(|(name, value)| format!("{}={}", percent_encode(name), percent_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Builds a `multipart/form-data` request body.
pub(crate) struct Multipart {
    boundary: String,
    body: Vec<u8>,
}

impl Multipart {
    pub(crate) fn new() -> Self {
        use std::hash::{BuildHasher, Hasher};

        let state = std::collections::hash_map::RandomState::new();
        let mut boundary = String::from("boundary");
        for round in 0..2u8 {
            let mut hasher = state.build_hasher();
            hasher.write_u8(round);
            boundary.push_str(&format!("{:016x}", hasher.finish()));
        }

        Multipart {
            boundary,
            body: Vec::new(),
        }
    }

    fn part(
        &mut self,
        name: &str,
        file_name: Option<&str>,
        content_type: Option<&str>,
        data: &[u8],
    ) {
        let quote = |value: &str| {
            value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace(['\r', '\n'], " ")
        };

        let mut head = format!(
            "--{}\r\nContent-Disposition: form-data; name=\"{}\"",
            self.boundary,
            quote(name)
        );
        if let Some(file_name) = file_name {
            head.push_str(&format!("; filename=\"{}\"", quote(file_name)));
        }
        head.push_str("\r\n");
        if let Some(content_type) = content_type {
            head.push_str(&format!("Content-Type: {content_type}\r\n"));
        }
        head.push_str("\r\n");

        self.body.extend_from_slice(head.as_bytes());
        self.body.extend_from_slice(data);
        self.body.extend_from_slice(b"\r\n");
    }

    fn value(&mut self, name: &str, value: Value, json: bool) {
        match value {
            Value::Null => {}
            Value::Array(items) if !json => {
                for item in items {
                    let nested = item.is_object() || item.is_array();
                    self.value(name, item, nested);
                }
            }
            Value::Object(_) | Value::Array(_) => self.part(
                name,
                None,
                Some("application/json"),
                value.to_string().as_bytes(),
            ),
            other if json => self.part(
                name,
                None,
                Some("application/json"),
                other.to_string().as_bytes(),
            ),
            other => {
                if let Some(text) = scalar(other) {
                    self.part(name, None, None, text.as_bytes());
                }
            }
        }
    }

    pub(crate) fn field<T: Serialize>(
        &mut self,
        name: &str,
        value: &T,
        json: bool,
    ) -> Result<(), Error> {
        let value = serde_json::to_value(value).map_err(Error::Serialize)?;
        self.value(name, value, json);
        Ok(())
    }

    pub(crate) fn file(&mut self, name: &str, file_name: &str, content: &[u8]) {
        self.part(
            name,
            Some(file_name),
            Some("application/octet-stream"),
            content,
        );
    }

    pub(crate) fn content_type(&self) -> String {
        format!("multipart/form-data; boundary={}", self.boundary)
    }

    pub(crate) fn finish(mut self) -> Vec<u8> {
        self.body
            .extend_from_slice(format!("--{}--\r\n", self.boundary).as_bytes());
        self.body
    }
}

pub(crate) async fn check_status(
    res: reqwest::Response,
    errors: &[crate::errors::ErrorMapping],
) -> Result<reqwest::Response, Error> {
    let status = res.status().as_u16();
    if status < 400 {
        return Ok(res);
    }

    let headers = res
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_owned(),
                String::from_utf8_lossy(value.as_bytes()).into_owned(),
            )
        })
        .collect();
    let bytes = res.bytes().await.map_err(Error::transport)?;
    let exact = status.to_string();
    let decoder = errors
        .iter()
        .find(|(patterns, _)| patterns.contains(&exact.as_str()))
        .or_else(|| {
            errors.iter().find(|(patterns, _)| {
                patterns
                    .iter()
                    .any(|pattern| crate::retries::matches_status(pattern, status))
            })
        })
        .or_else(|| {
            errors
                .iter()
                .find(|(patterns, _)| patterns.contains(&"default"))
        });

    Err(Error::Api(Box::new(crate::errors::ApiError {
        status,
        headers,
        data: decoder.and_then(|(_, decode)| decode(&bytes)),
        body: String::from_utf8_lossy(&bytes).into_owned(),
    })))
}

pub(crate) fn deserialize_some<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}

fn json_overlap(original: &serde_json::Value, candidate: &serde_json::Value) -> usize {
    use serde_json::Value;

    match (original, candidate) {
        (Value::Object(a), Value::Object(b)) => {
            1 + a
                .iter()
                .filter_map(|(key, value)| b.get(key).map(|other| json_overlap(value, other)))
                .sum::<usize>()
        }
        (Value::Array(a), Value::Array(b)) => {
            1 + a
                .iter()
                .zip(b)
                .map(|(value, other)| json_overlap(value, other))
                .sum::<usize>()
        }
        (a, b) if a == b => 1,
        _ => 0,
    }
}

/// Counts how much of `original` survives decoding into `candidate`, so the
/// union member that keeps the most data can be chosen.
pub(crate) fn union_score<T: Serialize>(original: &serde_json::Value, candidate: &T) -> usize {
    serde_json::to_value(candidate)
        .map(|candidate| json_overlap(original, &candidate))
        .unwrap_or(0)
}

pub(crate) fn decode<T: DeserializeOwned>(status: u16, bytes: &[u8]) -> Result<T, Error> {
    serde_json::from_slice(bytes).map_err(|source| Error::Decode {
        status,
        body: String::from_utf8_lossy(bytes).into_owned(),
        source,
    })
}

pub(crate) async fn read_empty(_res: reqwest::Response) -> Result<(), Error> {
    Ok(())
}

pub(crate) async fn read_text(res: reqwest::Response) -> Result<String, Error> {
    res.text().await.map_err(Error::transport)
}

pub(crate) async fn read_bytes(res: reqwest::Response) -> Result<Vec<u8>, Error> {
    Ok(res.bytes().await.map_err(Error::transport)?.to_vec())
}

pub(crate) async fn read_json<T: DeserializeOwned>(
    res: reqwest::Response,
    page: Option<&mut Value>,
) -> Result<T, Error> {
    let status = res.status().as_u16();
    let bytes = res.bytes().await.map_err(Error::transport)?;
    let value = decode(status, &bytes)?;
    if let Some(page) = page {
        *page = decode(status, &bytes)?;
    }
    Ok(value)
}

fn response_media_type(res: &reqwest::Response) -> Option<&str> {
    res.headers()
        .get(reqwest::header::CONTENT_TYPE)?
        .to_str()
        .ok()
        .and_then(|value| value.split(';').next())
        .map(str::trim)
}

pub(crate) fn matches_media_type(res: &reqwest::Response, expected: &str) -> bool {
    if expected == "*/*" {
        return true;
    }
    let Some(actual) = response_media_type(res) else {
        return false;
    };
    match expected.strip_suffix("/*") {
        Some(prefix) => actual
            .split_once('/')
            .is_some_and(|(kind, _)| kind.eq_ignore_ascii_case(prefix)),
        None => actual.eq_ignore_ascii_case(expected),
    }
}

pub(crate) fn unexpected_response(res: &reqwest::Response) -> Error {
    Error::UnexpectedResponse {
        status: res.status().as_u16(),
        content_type: response_media_type(res).map(str::to_owned),
    }
}

#[allow(dead_code)]
pub(crate) fn secret_header(
    req: reqwest::RequestBuilder,
    name: &'static str,
    value: &str,
) -> reqwest::RequestBuilder {
    match reqwest::header::HeaderValue::from_str(value) {
        Ok(mut header) => {
            header.set_sensitive(true);
            req.header(name, header)
        }
        Err(_) => req.header(name, value),
    }
}
