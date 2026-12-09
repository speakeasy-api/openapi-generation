#![allow(unused_imports)]
#![allow(
    clippy::doc_lazy_continuation,
    clippy::large_enum_variant,
    clippy::disallowed_names
)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OperationWithLeadingAndTrailingUnderscoresRequest {
    /// This parameter will not be filled in with the queryParam1 global because it uses x-speakeasy-name-override which results in a non-matching name.
    pub qp1: String,
}

impl OperationWithLeadingAndTrailingUnderscoresRequest {
    /// Creates a value from its required fields.
    pub fn new(qp1: impl Into<String>) -> Self {
        Self { qp1: qp1.into() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PostFileRequest {
    /// A file
    #[serde(rename = "file")]
    pub upload: crate::models::shared::File,
}

impl PostFileRequest {
    /// Creates a value from its required fields.
    pub fn new(upload: crate::models::shared::File) -> Self {
        Self { upload }
    }
}

/// A union of two types.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum OneOfWithUnionDescription {
    ExhaustiveObject(crate::models::shared::ExhaustiveObject),
    SimpleObject(crate::models::shared::SimpleObject),
}

impl ::std::convert::From<crate::models::shared::ExhaustiveObject> for OneOfWithUnionDescription {
    fn from(value: crate::models::shared::ExhaustiveObject) -> Self {
        Self::ExhaustiveObject(value)
    }
}

impl ::std::convert::From<crate::models::shared::SimpleObject> for OneOfWithUnionDescription {
    fn from(value: crate::models::shared::SimpleObject) -> Self {
        Self::SimpleObject(value)
    }
}

impl<'de> Deserialize<'de> for OneOfWithUnionDescription {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, OneOfWithUnionDescription)> = None;
        if let Ok(v) =
            serde_json::from_value::<crate::models::shared::ExhaustiveObject>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, OneOfWithUnionDescription::ExhaustiveObject(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<crate::models::shared::SimpleObject>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, OneOfWithUnionDescription::SimpleObject(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of OneOfWithUnionDescription",
            )),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimpleAllOf {
    /// A string property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub str: Option<String>,
    /// A boolean property.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bool: Option<bool>,
}

impl SimpleAllOf {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            str: None,
            bool: None,
        }
    }

    /// Sets `str`.
    pub fn with_str(mut self, value: impl Into<String>) -> Self {
        self.str = Some(value.into());
        self
    }

    /// Sets `bool`.
    pub fn with_bool(mut self, value: bool) -> Self {
        self.bool = Some(value);
        self
    }
}

/// An object with allOf and factored out properties.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AllOfWithFactoredOutProperties {
    /// An overriding property.
    #[serde(
        rename = "anOverridingProperty",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub an_overriding_property: Option<String>,
    /// Another property.
    #[serde(
        rename = "anotherProperty",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub another_property: Option<String>,
    /// An extra property.
    #[serde(
        rename = "anExtraProperty",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub an_extra_property: Option<String>,
}

impl AllOfWithFactoredOutProperties {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            an_overriding_property: None,
            another_property: None,
            an_extra_property: None,
        }
    }

    /// Sets `an_overriding_property`.
    pub fn with_an_overriding_property(mut self, value: impl Into<String>) -> Self {
        self.an_overriding_property = Some(value.into());
        self
    }

    /// Sets `another_property`.
    pub fn with_another_property(mut self, value: impl Into<String>) -> Self {
        self.another_property = Some(value.into());
        self
    }

    /// Sets `an_extra_property`.
    pub fn with_an_extra_property(mut self, value: impl Into<String>) -> Self {
        self.an_extra_property = Some(value.into());
        self
    }
}

/// OK
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetPolymorphismResponseBody {
    /// A union of two types.
    #[serde(
        rename = "oneOfWithUnionDescription",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub one_of_with_union_description: Option<crate::models::operations::OneOfWithUnionDescription>,
    /// A union of two types with factored out properties.
    #[serde(
        rename = "oneOfWithFactoredOutProperties",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub one_of_with_factored_out_properties:
        Option<crate::models::shared::OneOfWithFactoredOutProperties>,
    #[serde(
        rename = "simpleAllOf",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub simple_all_of: Option<crate::models::operations::SimpleAllOf>,
    /// An object with allOf and factored out properties.
    #[serde(
        rename = "allOfWithFactoredOutProperties",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub all_of_with_factored_out_properties:
        Option<crate::models::operations::AllOfWithFactoredOutProperties>,
    #[serde(
        rename = "circularUnion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub circular_union: Option<Box<crate::models::shared::CircularUnion>>,
    /// A form field schema that can be recursive - the array type variant contains an array of RecursiveFormField items.
    #[serde(
        rename = "recursiveFormField",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub recursive_form_field: Option<Box<crate::models::shared::RecursiveFormField>>,
}

impl GetPolymorphismResponseBody {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            one_of_with_union_description: None,
            one_of_with_factored_out_properties: None,
            simple_all_of: None,
            all_of_with_factored_out_properties: None,
            circular_union: None,
            recursive_form_field: None,
        }
    }

    /// Sets `one_of_with_union_description`.
    pub fn with_one_of_with_union_description(
        mut self,
        value: impl Into<crate::models::operations::OneOfWithUnionDescription>,
    ) -> Self {
        self.one_of_with_union_description = Some(value.into());
        self
    }

    /// Sets `one_of_with_factored_out_properties`.
    pub fn with_one_of_with_factored_out_properties(
        mut self,
        value: impl Into<crate::models::shared::OneOfWithFactoredOutProperties>,
    ) -> Self {
        self.one_of_with_factored_out_properties = Some(value.into());
        self
    }

    /// Sets `simple_all_of`.
    pub fn with_simple_all_of(mut self, value: crate::models::operations::SimpleAllOf) -> Self {
        self.simple_all_of = Some(value);
        self
    }

    /// Sets `all_of_with_factored_out_properties`.
    pub fn with_all_of_with_factored_out_properties(
        mut self,
        value: crate::models::operations::AllOfWithFactoredOutProperties,
    ) -> Self {
        self.all_of_with_factored_out_properties = Some(value);
        self
    }

    /// Sets `circular_union`.
    pub fn with_circular_union(
        mut self,
        value: impl Into<Box<crate::models::shared::CircularUnion>>,
    ) -> Self {
        self.circular_union = Some(value.into());
        self
    }

    /// Sets `recursive_form_field`.
    pub fn with_recursive_form_field(
        mut self,
        value: impl Into<Box<crate::models::shared::RecursiveFormField>>,
    ) -> Self {
        self.recursive_form_field = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct GetUnionErrorsRequest {
    pub page: i64,
}

impl GetUnionErrorsRequest {
    /// Creates a value from its required fields.
    pub fn new(page: i64) -> Self {
        Self { page }
    }
}

/// Something went wrong
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GetUnionErrorsClientErrorResponseBody {
    TaggedError1(crate::models::shared::TaggedError1),
    TaggedError2(crate::models::shared::TaggedError2),
}

impl ::std::convert::From<crate::models::shared::TaggedError1>
    for GetUnionErrorsClientErrorResponseBody
{
    fn from(value: crate::models::shared::TaggedError1) -> Self {
        Self::TaggedError1(value)
    }
}

impl ::std::convert::From<crate::models::shared::TaggedError2>
    for GetUnionErrorsClientErrorResponseBody
{
    fn from(value: crate::models::shared::TaggedError2) -> Self {
        Self::TaggedError2(value)
    }
}

impl<'de> Deserialize<'de> for GetUnionErrorsClientErrorResponseBody {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let tag = value
            .get("tag")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        match tag.as_str() {
            "tag1" => serde_json::from_value::<crate::models::shared::TaggedError1>(value)
                .map(GetUnionErrorsClientErrorResponseBody::TaggedError1)
                .map_err(serde::de::Error::custom),
            "tag2" => serde_json::from_value::<crate::models::shared::TaggedError2>(value)
                .map(GetUnionErrorsClientErrorResponseBody::TaggedError2)
                .map_err(serde::de::Error::custom),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized {} value {:?}",
                "tag", other
            ))),
        }
    }
}

/// Internal Server Error
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GetUnionErrorsInternalServerErrorResponseBody {
    ErrorType1(crate::models::shared::ErrorType1),
    ErrorType2(crate::models::shared::ErrorType2),
}

impl ::std::convert::From<crate::models::shared::ErrorType1>
    for GetUnionErrorsInternalServerErrorResponseBody
{
    fn from(value: crate::models::shared::ErrorType1) -> Self {
        Self::ErrorType1(value)
    }
}

impl ::std::convert::From<crate::models::shared::ErrorType2>
    for GetUnionErrorsInternalServerErrorResponseBody
{
    fn from(value: crate::models::shared::ErrorType2) -> Self {
        Self::ErrorType2(value)
    }
}

impl<'de> Deserialize<'de> for GetUnionErrorsInternalServerErrorResponseBody {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, GetUnionErrorsInternalServerErrorResponseBody)> = None;
        if let Ok(v) = serde_json::from_value::<crate::models::shared::ErrorType1>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((
                    score,
                    GetUnionErrorsInternalServerErrorResponseBody::ErrorType1(v),
                ));
            }
        }
        if let Ok(v) = serde_json::from_value::<crate::models::shared::ErrorType2>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((
                    score,
                    GetUnionErrorsInternalServerErrorResponseBody::ErrorType2(v),
                ));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of GetUnionErrorsInternalServerErrorResponseBody",
            )),
        }
    }
}

/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetUnionErrorsResponseBody {
    pub pages: Vec<String>,
}

impl GetUnionErrorsResponseBody {
    /// Creates a value from its required fields.
    pub fn new(pages: Vec<String>) -> Self {
        Self { pages }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct GetRequestBodyFlattenedAwayRequest {}

impl GetRequestBodyFlattenedAwayRequest {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Emoji {
    #[serde(rename = "wave")]
    Wave,
    #[serde(rename = "smiley")]
    Smiley,
    #[serde(rename = "thumbsup")]
    Thumbsup,
    #[serde(rename = "tada")]
    Tada,
}

impl Emoji {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            Emoji::Wave => "wave",
            Emoji::Smiley => "smiley",
            Emoji::Thumbsup => "thumbsup",
            Emoji::Tada => "tada",
        }
    }
}

impl std::fmt::Display for Emoji {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Emoji {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for Emoji {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "wave" => Ok(Emoji::Wave),
            "smiley" => Ok(Emoji::Smiley),
            "thumbsup" => Ok(Emoji::Thumbsup),
            "tada" => Ok(Emoji::Tada),
            other => Err(format!("unrecognized Emoji value {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetFullyFlattenedRequestRequestBody {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji: Option<crate::models::operations::Emoji>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gif: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private: Option<bool>,
}

impl GetFullyFlattenedRequestRequestBody {
    /// Creates a value from its required fields.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            emoji: None,
            gif: None,
            reply: None,
            private: None,
        }
    }

    /// Sets `emoji`.
    pub fn with_emoji(mut self, value: crate::models::operations::Emoji) -> Self {
        self.emoji = Some(value);
        self
    }

    /// Sets `gif`.
    pub fn with_gif(mut self, value: impl Into<String>) -> Self {
        self.gif = Some(value.into());
        self
    }

    /// Sets `reply`.
    pub fn with_reply(mut self, value: bool) -> Self {
        self.reply = Some(value);
        self
    }

    /// Sets `private`.
    pub fn with_private(mut self, value: bool) -> Self {
        self.private = Some(value);
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct GetFullyFlattenedRequestRequest {
    pub lang: String,
    pub max_length: Option<i64>,
    pub request_body: crate::models::operations::GetFullyFlattenedRequestRequestBody,
}

impl GetFullyFlattenedRequestRequest {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(
        lang: impl Into<String>,
        request_body: crate::models::operations::GetFullyFlattenedRequestRequestBody,
    ) -> Self {
        Self::new_inner(lang.into(), request_body)
    }

    fn new_inner(
        lang: String,
        request_body: crate::models::operations::GetFullyFlattenedRequestRequestBody,
    ) -> Self {
        Self {
            lang,
            max_length: None,
            request_body,
        }
    }

    /// Sets `max_length`.
    pub fn with_max_length(mut self, value: i64) -> Self {
        self.max_length = Some(value);
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateWithUnionRequest {
    /// If true, validates without creating
    pub dry_run: Option<bool>,
    pub shape_request: crate::models::shared::ShapeRequest,
}

impl CreateWithUnionRequest {
    /// Creates a value from its required fields.
    pub fn new(shape_request: crate::models::shared::ShapeRequest) -> Self {
        Self {
            dry_run: None,
            shape_request,
        }
    }

    /// Sets `dry_run`.
    pub fn with_dry_run(mut self, value: bool) -> Self {
        self.dry_run = Some(value);
        self
    }
}

/// OK
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CreateWithUnionResponseBody {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// A discriminated union of shape types
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<crate::models::shared::Shape>,
}

impl CreateWithUnionResponseBody {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            id: None,
            shape: None,
        }
    }

    /// Sets `id`.
    pub fn with_id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Sets `shape`.
    pub fn with_shape(mut self, value: impl Into<crate::models::shared::Shape>) -> Self {
        self.shape = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TestEndpointRequestBody {
    pub test: String,
}

impl TestEndpointRequestBody {
    /// Creates a value from its required fields.
    pub fn new(test: impl Into<String>) -> Self {
        Self { test: test.into() }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct TestEndpointRequest {
    pub test_name: String,
    pub request_body: crate::models::operations::TestEndpointRequestBody,
}

impl TestEndpointRequest {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(
        test_name: impl Into<String>,
        request_body: crate::models::operations::TestEndpointRequestBody,
    ) -> Self {
        Self::new_inner(test_name.into(), request_body)
    }

    fn new_inner(
        test_name: String,
        request_body: crate::models::operations::TestEndpointRequestBody,
    ) -> Self {
        Self {
            test_name,
            request_body,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct GetUserRequest {
    pub id: String,
}

impl GetUserRequest {
    /// Creates a value from its required fields.
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct UpdateUserRequest {
    pub id: String,
    pub user: crate::models::shared::User,
}

impl UpdateUserRequest {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(id: impl Into<String>, user: crate::models::shared::User) -> Self {
        Self::new_inner(id.into(), user)
    }

    fn new_inner(id: String, user: crate::models::shared::User) -> Self {
        Self { id, user }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct DeleteUserRequest {
    pub id: String,
}

impl DeleteUserRequest {
    /// Creates a value from its required fields.
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LoginResponseBody {
    pub token: String,
}

impl LoginResponseBody {
    /// Creates a value from its required fields.
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
        }
    }
}

/// OK
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ValidateResponseBody {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "lastLogin", default, skip_serializing_if = "Option::is_none")]
    pub last_login: Option<crate::types::DateTime>,
}

impl ValidateResponseBody {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            valid: None,
            id: None,
            last_login: None,
        }
    }

    /// Sets `valid`.
    pub fn with_valid(mut self, value: bool) -> Self {
        self.valid = Some(value);
        self
    }

    /// Sets `id`.
    pub fn with_id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Sets `last_login`.
    pub fn with_last_login(mut self, value: impl Into<crate::types::DateTime>) -> Self {
        self.last_login = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ChatRequest {
    ChatModelRequest(crate::models::shared::ChatModelRequest),
    ChatAgentRequest(crate::models::shared::ChatAgentRequest),
}

impl ::std::convert::From<crate::models::shared::ChatModelRequest> for ChatRequest {
    fn from(value: crate::models::shared::ChatModelRequest) -> Self {
        Self::ChatModelRequest(value)
    }
}

impl ::std::convert::From<crate::models::shared::ChatAgentRequest> for ChatRequest {
    fn from(value: crate::models::shared::ChatAgentRequest) -> Self {
        Self::ChatAgentRequest(value)
    }
}

impl<'de> Deserialize<'de> for ChatRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, ChatRequest)> = None;
        if let Ok(v) =
            serde_json::from_value::<crate::models::shared::ChatModelRequest>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, ChatRequest::ChatModelRequest(v)));
            }
        }
        if let Ok(v) =
            serde_json::from_value::<crate::models::shared::ChatAgentRequest>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, ChatRequest::ChatAgentRequest(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of ChatRequest",
            )),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Data {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

impl Data {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self { content: None }
    }

    /// Sets `content`.
    pub fn with_content(mut self, value: impl Into<String>) -> Self {
        self.content = Some(value.into());
        self
    }
}

/// A stream containing chat completion tokens
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatStream {
    pub data: crate::models::operations::Data,
}

impl ChatStream {
    /// Creates a value from its required fields.
    pub fn new(data: crate::models::operations::Data) -> Self {
        Self { data }
    }
}

/// A stream containing chat completion tokens
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatResponseBody {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
}

impl ChatResponseBody {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self { data: None }
    }

    /// Sets `data`.
    pub fn with_data(mut self, value: impl Into<String>) -> Self {
        self.data = Some(value.into());
        self
    }
}

/// String enum with x-speakeasy-enums as array (full coverage)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum StringArrayFormat {
    #[serde(rename = "pending_review")]
    AwaitingReviewProcess,
    #[serde(rename = "approved_final")]
    CompletelyApprovedAndFinalized,
    #[serde(rename = "rejected_permanently")]
    PermanentlyRejectedForever,
    #[serde(rename = "arch_x86")]
    X8664,
    #[serde(rename = "mobile_ios")]
    IOSApp,
    #[serde(rename = "custom_field")]
    MyCUSTOMName,
}

impl StringArrayFormat {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            StringArrayFormat::AwaitingReviewProcess => "pending_review",
            StringArrayFormat::CompletelyApprovedAndFinalized => "approved_final",
            StringArrayFormat::PermanentlyRejectedForever => "rejected_permanently",
            StringArrayFormat::X8664 => "arch_x86",
            StringArrayFormat::IOSApp => "mobile_ios",
            StringArrayFormat::MyCUSTOMName => "custom_field",
        }
    }
}

impl std::fmt::Display for StringArrayFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for StringArrayFormat {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for StringArrayFormat {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "pending_review" => Ok(StringArrayFormat::AwaitingReviewProcess),
            "approved_final" => Ok(StringArrayFormat::CompletelyApprovedAndFinalized),
            "rejected_permanently" => Ok(StringArrayFormat::PermanentlyRejectedForever),
            "arch_x86" => Ok(StringArrayFormat::X8664),
            "mobile_ios" => Ok(StringArrayFormat::IOSApp),
            "custom_field" => Ok(StringArrayFormat::MyCUSTOMName),
            other => Err(format!("unrecognized StringArrayFormat value {:?}", other)),
        }
    }
}

/// String enum with x-speakeasy-enums as map (full coverage)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum StringMapFormat {
    #[serde(rename = "low_priority")]
    MinimalImportanceLevel,
    #[serde(rename = "medium_priority")]
    ModerateImportanceLevel,
    #[serde(rename = "high_priority")]
    SignificantImportanceLevel,
    #[serde(rename = "critical_urgent")]
    ExtremelyUrgentAndCritical,
}

impl StringMapFormat {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            StringMapFormat::MinimalImportanceLevel => "low_priority",
            StringMapFormat::ModerateImportanceLevel => "medium_priority",
            StringMapFormat::SignificantImportanceLevel => "high_priority",
            StringMapFormat::ExtremelyUrgentAndCritical => "critical_urgent",
        }
    }
}

impl std::fmt::Display for StringMapFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for StringMapFormat {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for StringMapFormat {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "low_priority" => Ok(StringMapFormat::MinimalImportanceLevel),
            "medium_priority" => Ok(StringMapFormat::ModerateImportanceLevel),
            "high_priority" => Ok(StringMapFormat::SignificantImportanceLevel),
            "critical_urgent" => Ok(StringMapFormat::ExtremelyUrgentAndCritical),
            other => Err(format!("unrecognized StringMapFormat value {:?}", other)),
        }
    }
}

/// String enum with x-speakeasy-enums as map (partial coverage)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum StringPartialMapFormat {
    #[serde(rename = "draft_mode")]
    InitialDraftVersion,
    #[serde(rename = "under_review")]
    UnderReview,
    #[serde(rename = "published_live")]
    LivePublishedContent,
    #[serde(rename = "archived_old")]
    ArchivedOld,
}

impl StringPartialMapFormat {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            StringPartialMapFormat::InitialDraftVersion => "draft_mode",
            StringPartialMapFormat::UnderReview => "under_review",
            StringPartialMapFormat::LivePublishedContent => "published_live",
            StringPartialMapFormat::ArchivedOld => "archived_old",
        }
    }
}

impl std::fmt::Display for StringPartialMapFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for StringPartialMapFormat {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for StringPartialMapFormat {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "draft_mode" => Ok(StringPartialMapFormat::InitialDraftVersion),
            "under_review" => Ok(StringPartialMapFormat::UnderReview),
            "published_live" => Ok(StringPartialMapFormat::LivePublishedContent),
            "archived_old" => Ok(StringPartialMapFormat::ArchivedOld),
            other => Err(format!(
                "unrecognized StringPartialMapFormat value {:?}",
                other
            )),
        }
    }
}

/// Integer enum with x-speakeasy-enums as map (full coverage)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IntegerMapFormat {
    ContinueProcessingRequest,
    SuccessfulOperationComplete,
    RedirectToAnotherLocation,
    ClientSideErrorOccurred,
}

impl IntegerMapFormat {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i64 {
        match self {
            IntegerMapFormat::ContinueProcessingRequest => 100,
            IntegerMapFormat::SuccessfulOperationComplete => 200,
            IntegerMapFormat::RedirectToAnotherLocation => 300,
            IntegerMapFormat::ClientSideErrorOccurred => 400,
        }
    }
}

impl Serialize for IntegerMapFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntegerMapFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i64::deserialize(deserializer)? {
            100 => Ok(IntegerMapFormat::ContinueProcessingRequest),
            200 => Ok(IntegerMapFormat::SuccessfulOperationComplete),
            300 => Ok(IntegerMapFormat::RedirectToAnotherLocation),
            400 => Ok(IntegerMapFormat::ClientSideErrorOccurred),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized IntegerMapFormat value {}",
                other
            ))),
        }
    }
}

/// Integer enum with x-speakeasy-enums as map (partial coverage)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IntegerPartialMapFormat {
    PrimaryFirstOption,
    Two,
    MiddleThirdChoice,
    Four,
    FinalFifthSelection,
}

impl IntegerPartialMapFormat {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i64 {
        match self {
            IntegerPartialMapFormat::PrimaryFirstOption => 1,
            IntegerPartialMapFormat::Two => 2,
            IntegerPartialMapFormat::MiddleThirdChoice => 3,
            IntegerPartialMapFormat::Four => 4,
            IntegerPartialMapFormat::FinalFifthSelection => 5,
        }
    }
}

impl Serialize for IntegerPartialMapFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntegerPartialMapFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i64::deserialize(deserializer)? {
            1 => Ok(IntegerPartialMapFormat::PrimaryFirstOption),
            2 => Ok(IntegerPartialMapFormat::Two),
            3 => Ok(IntegerPartialMapFormat::MiddleThirdChoice),
            4 => Ok(IntegerPartialMapFormat::Four),
            5 => Ok(IntegerPartialMapFormat::FinalFifthSelection),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized IntegerPartialMapFormat value {}",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TestEnumFormatsRequest {
    /// String enum with x-speakeasy-enums as array (full coverage)
    #[serde(rename = "stringArrayFormat")]
    pub string_array_format: crate::models::operations::StringArrayFormat,
    /// String enum with x-speakeasy-enums as map (full coverage)
    #[serde(rename = "stringMapFormat")]
    pub string_map_format: crate::models::operations::StringMapFormat,
    /// String enum with x-speakeasy-enums as map (partial coverage)
    #[serde(rename = "stringPartialMapFormat")]
    pub string_partial_map_format: crate::models::operations::StringPartialMapFormat,
    /// Integer enum with x-speakeasy-enums as map (full coverage)
    #[serde(rename = "integerMapFormat")]
    pub integer_map_format: crate::models::operations::IntegerMapFormat,
    /// Integer enum with x-speakeasy-enums as map (partial coverage)
    #[serde(rename = "integerPartialMapFormat")]
    pub integer_partial_map_format: crate::models::operations::IntegerPartialMapFormat,
}

/// The required fields for [`TestEnumFormatsRequest::new`].
pub struct TestEnumFormatsRequestParams {
    /// String enum with x-speakeasy-enums as array (full coverage)
    pub string_array_format: crate::models::operations::StringArrayFormat,
    /// String enum with x-speakeasy-enums as map (full coverage)
    pub string_map_format: crate::models::operations::StringMapFormat,
    /// String enum with x-speakeasy-enums as map (partial coverage)
    pub string_partial_map_format: crate::models::operations::StringPartialMapFormat,
    /// Integer enum with x-speakeasy-enums as map (full coverage)
    pub integer_map_format: crate::models::operations::IntegerMapFormat,
    /// Integer enum with x-speakeasy-enums as map (partial coverage)
    pub integer_partial_map_format: crate::models::operations::IntegerPartialMapFormat,
}

impl TestEnumFormatsRequest {
    /// Creates a value from its required fields.
    pub fn new(params: TestEnumFormatsRequestParams) -> Self {
        Self {
            string_array_format: params.string_array_format,
            string_map_format: params.string_map_format,
            string_partial_map_format: params.string_partial_map_format,
            integer_map_format: params.integer_map_format,
            integer_partial_map_format: params.integer_partial_map_format,
        }
    }
}

/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TestEnumFormatsResponseBody {
    pub message: String,
}

impl TestEnumFormatsResponseBody {
    /// Creates a value from its required fields.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BinaryAndStringUploadRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binary: Option<crate::types::Base64Bytes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub string: Option<String>,
}

impl BinaryAndStringUploadRequest {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            binary: None,
            string: None,
        }
    }

    /// Sets `binary`.
    pub fn with_binary(mut self, value: impl Into<crate::types::Base64Bytes>) -> Self {
        self.binary = Some(value.into());
        self
    }

    /// Sets `string`.
    pub fn with_string(mut self, value: impl Into<String>) -> Self {
        self.string = Some(value.into());
        self
    }
}

/// OK
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GetErrorInUnionResponseBody {
    Error(crate::models::shared::Error),
    TaggedError1(crate::models::shared::TaggedError1),
}

impl ::std::convert::From<crate::models::shared::Error> for GetErrorInUnionResponseBody {
    fn from(value: crate::models::shared::Error) -> Self {
        Self::Error(value)
    }
}

impl ::std::convert::From<crate::models::shared::TaggedError1> for GetErrorInUnionResponseBody {
    fn from(value: crate::models::shared::TaggedError1) -> Self {
        Self::TaggedError1(value)
    }
}

impl<'de> Deserialize<'de> for GetErrorInUnionResponseBody {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, GetErrorInUnionResponseBody)> = None;
        if let Ok(v) = serde_json::from_value::<crate::models::shared::Error>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, GetErrorInUnionResponseBody::Error(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<crate::models::shared::TaggedError1>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, GetErrorInUnionResponseBody::TaggedError1(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of GetErrorInUnionResponseBody",
            )),
        }
    }
}

/// OK
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetDuplicateExportCollisionResponseBody {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

impl GetDuplicateExportCollisionResponseBody {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self { result: None }
    }

    /// Sets `result`.
    pub fn with_result(mut self, value: impl Into<String>) -> Self {
        self.result = Some(value.into());
        self
    }
}

/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetEmptyObjectErrorResponseBody {
    pub success: bool,
}

impl GetEmptyObjectErrorResponseBody {
    /// Creates a value from its required fields.
    pub fn new(success: bool) -> Self {
        Self { success }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ParenthesesInPathAllowedRequest {
    pub id: String,
    pub template_braces_test: crate::models::shared::TemplateBracesTest,
}

impl ParenthesesInPathAllowedRequest {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(
        id: impl Into<String>,
        template_braces_test: crate::models::shared::TemplateBracesTest,
    ) -> Self {
        Self::new_inner(id.into(), template_braces_test)
    }

    fn new_inner(
        id: String,
        template_braces_test: crate::models::shared::TemplateBracesTest,
    ) -> Self {
        Self {
            id,
            template_braces_test,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OutputModality {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

impl OutputModality {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            OutputModality::Text => "text",
            OutputModality::Image => "image",
        }
    }
}

impl std::fmt::Display for OutputModality {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for OutputModality {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for OutputModality {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "text" => Ok(OutputModality::Text),
            "image" => Ok(OutputModality::Image),
            other => Err(format!("unrecognized OutputModality value {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RenderAssetRequest {
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_modalities: Option<Vec<crate::models::operations::OutputModality>>,
}

impl RenderAssetRequest {
    /// Creates a value from its required fields.
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            output_modalities: None,
        }
    }

    /// Sets `output_modalities`.
    pub fn with_output_modalities(
        mut self,
        value: Vec<crate::models::operations::OutputModality>,
    ) -> Self {
        self.output_modalities = Some(value);
        self
    }
}

/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetStream {
    /// The result of a render request.
    pub data: crate::models::shared::AssetResult,
}

impl AssetStream {
    /// Creates a value from its required fields.
    pub fn new(data: crate::models::shared::AssetResult) -> Self {
        Self { data }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct GetAssetRequest {
    pub id: String,
    pub stream: Option<bool>,
}

impl GetAssetRequest {
    /// Creates a value from its required fields.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            stream: None,
        }
    }

    /// Sets `stream`.
    pub fn with_stream(mut self, value: bool) -> Self {
        self.stream = Some(value);
        self
    }
}

/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetStatusStream {
    /// The result of a render request.
    pub data: crate::models::shared::AssetResult,
}

impl AssetStatusStream {
    /// Creates a value from its required fields.
    pub fn new(data: crate::models::shared::AssetResult) -> Self {
        Self { data }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct GetPositionalDefaultRequest {
    pub id: String,
}

impl GetPositionalDefaultRequest {
    /// Creates a value from its required fields.
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetErrorOnlyExampleResponseBody {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The required fields for [`GetErrorOnlyExampleResponseBody::new`].
pub struct GetErrorOnlyExampleResponseBodyParams {
    pub id: String,
    pub name: String,
}

impl GetErrorOnlyExampleResponseBody {
    /// Creates a value from its required fields.
    pub fn new(params: GetErrorOnlyExampleResponseBodyParams) -> Self {
        Self {
            id: params.id,
            name: params.name,
            status: None,
        }
    }

    /// Sets `status`.
    pub fn with_status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }
}

#[cfg(feature = "tag1")]
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthSecurity {
    #[serde(rename = "accessToken")]
    pub access_token: String,
}

#[cfg(feature = "tag1")]
impl AuthSecurity {
    /// Creates a value from its required fields.
    pub fn new(access_token: impl Into<String>) -> Self {
        Self {
            access_token: access_token.into(),
        }
    }
}

#[cfg(feature = "tag1")]
impl std::fmt::Debug for AuthSecurity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthSecurity").finish_non_exhaustive()
    }
}

#[cfg(feature = "tag1")]
/// An [enum](https://enum.com) "query parameter"
/// that is not easily described in a single line.
///
/// **Available Values:**
/// | Value | Description |
/// |-------|-------------|
/// | 0     | No data     |
/// | 1     | Partial     |
/// | 2     | Complete    |
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum QueryParam2 {
    Zero,
    One,
    Two,
}

#[cfg(feature = "tag1")]
impl QueryParam2 {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i64 {
        match self {
            QueryParam2::Zero => 0,
            QueryParam2::One => 1,
            QueryParam2::Two => 2,
        }
    }
}

#[cfg(feature = "tag1")]
impl Serialize for QueryParam2 {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

#[cfg(feature = "tag1")]
impl<'de> Deserialize<'de> for QueryParam2 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i64::deserialize(deserializer)? {
            0 => Ok(QueryParam2::Zero),
            1 => Ok(QueryParam2::One),
            2 => Ok(QueryParam2::Two),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized QueryParam2 value {}",
                other
            ))),
        }
    }
}

#[cfg(feature = "tag1")]
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ListTest1Request {
    pub page: i64,
    pub query_param1: Option<String>,
    /// An [enum](https://enum.com) "query parameter"
    /// that is not easily described in a single line.
    ///
    /// **Available Values:**
    /// | Value | Description |
    /// |-------|-------------|
    /// | 0     | No data     |
    /// | 1     | Partial     |
    /// | 2     | Complete    |
    pub query_param2: crate::models::operations::QueryParam2,
    pub header_param1: String,
}

#[cfg(feature = "tag1")]
impl ListTest1Request {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(
        page: i64,
        query_param2: crate::models::operations::QueryParam2,
        header_param1: impl Into<String>,
    ) -> Self {
        Self::new_inner(page, query_param2, header_param1.into())
    }

    fn new_inner(
        page: i64,
        query_param2: crate::models::operations::QueryParam2,
        header_param1: String,
    ) -> Self {
        Self {
            page,
            query_param1: None,
            query_param2,
            header_param1,
        }
    }

    /// Sets `query_param1`.
    pub fn with_query_param1(mut self, value: impl Into<String>) -> Self {
        self.query_param1 = Some(value.into());
        self
    }
}

#[cfg(feature = "tag1")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ResultArray {
    pub test1: String,
}

#[cfg(feature = "tag1")]
impl ResultArray {
    /// Creates a value from its required fields.
    pub fn new(test1: impl Into<String>) -> Self {
        Self {
            test1: test1.into(),
        }
    }
}

#[cfg(feature = "tag1")]
/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ListTest1ResponseBody {
    #[serde(rename = "resultArray")]
    pub result_array: Vec<crate::models::operations::ResultArray>,
    #[serde(rename = "totalCount")]
    pub total_count: i64,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<crate::models::shared::Enum>,
}

#[cfg(feature = "tag1")]
impl ListTest1ResponseBody {
    /// Creates a value from its required fields.
    pub fn new(
        result_array: Vec<crate::models::operations::ResultArray>,
        total_count: i64,
    ) -> Self {
        Self {
            result_array,
            total_count,
            r#type: None,
        }
    }

    /// Sets `r#type`.
    pub fn with_type(mut self, value: crate::models::shared::Enum) -> Self {
        self.r#type = Some(value);
        self
    }
}

#[cfg(feature = "tag1")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct File {
    #[serde(rename = "fileName")]
    pub file_name: String,
    pub content: crate::types::Binary,
}

#[cfg(feature = "tag1")]
impl File {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(file_name: impl Into<String>, content: impl Into<crate::types::Binary>) -> Self {
        Self::new_inner(file_name.into(), content.into())
    }

    fn new_inner(file_name: String, content: crate::types::Binary) -> Self {
        Self { file_name, content }
    }
}

#[cfg(feature = "tag1")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Attachment {
    #[serde(rename = "fileName")]
    pub file_name: String,
    pub content: crate::types::Binary,
}

#[cfg(feature = "tag1")]
impl Attachment {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(file_name: impl Into<String>, content: impl Into<crate::types::Binary>) -> Self {
        Self::new_inner(file_name.into(), content.into())
    }

    fn new_inner(file_name: String, content: crate::types::Binary) -> Self {
        Self { file_name, content }
    }
}

#[cfg(feature = "tag1")]
/// JSON metadata about the file
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Metadata {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

#[cfg(feature = "tag1")]
impl Metadata {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            tags: None,
        }
    }

    /// Sets `title`.
    pub fn with_title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Sets `description`.
    pub fn with_description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Sets `tags`.
    pub fn with_tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }
}

#[cfg(feature = "tag1")]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PostFileWithEncodingRequest {
    /// The file to upload (supports CSV, PNG, JPEG, or PDF)
    pub file: crate::models::operations::File,
    /// An optional binary attachment
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<crate::models::operations::Attachment>,
    /// Optional custom file name
    #[serde(rename = "fileName", default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// Purpose of the file upload
    #[serde(
        rename = "filePurpose",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub file_purpose: Option<String>,
    /// JSON metadata about the file
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<crate::models::operations::Metadata>,
}

#[cfg(feature = "tag1")]
impl PostFileWithEncodingRequest {
    /// Creates a value from its required fields.
    pub fn new(file: crate::models::operations::File) -> Self {
        Self {
            file,
            attachment: None,
            file_name: None,
            file_purpose: None,
            metadata: None,
        }
    }

    /// Sets `attachment`.
    pub fn with_attachment(mut self, value: crate::models::operations::Attachment) -> Self {
        self.attachment = Some(value);
        self
    }

    /// Sets `file_name`.
    pub fn with_file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    /// Sets `file_purpose`.
    pub fn with_file_purpose(mut self, value: impl Into<String>) -> Self {
        self.file_purpose = Some(value.into());
        self
    }

    /// Sets `metadata`.
    pub fn with_metadata(mut self, value: crate::models::operations::Metadata) -> Self {
        self.metadata = Some(value);
        self
    }
}

#[cfg(feature = "tag1")]
/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PostFileWithEncodingResponseBody {
    #[serde(rename = "fileName")]
    pub file_name: String,
    pub size: i64,
    #[serde(
        rename = "contentType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub content_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,
}

#[cfg(feature = "tag1")]
impl PostFileWithEncodingResponseBody {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(file_name: impl Into<String>, size: i64) -> Self {
        Self::new_inner(file_name.into(), size)
    }

    fn new_inner(file_name: String, size: i64) -> Self {
        Self {
            file_name,
            size,
            content_type: None,
            metadata: None,
        }
    }

    /// Sets `content_type`.
    pub fn with_content_type(mut self, value: impl Into<String>) -> Self {
        self.content_type = Some(value.into());
        self
    }

    /// Sets `metadata`.
    pub fn with_metadata(
        mut self,
        value: std::collections::HashMap<String, serde_json::Value>,
    ) -> Self {
        self.metadata = Some(value);
        self
    }
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PostTest2Request {
    pub deprecated_query_param1: Option<String>,
    pub deprecated_query_param2: Option<String>,
    pub test2_request: crate::models::shared::Test2Request,
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
impl PostTest2Request {
    /// Creates a value from its required fields.
    pub fn new(test2_request: crate::models::shared::Test2Request) -> Self {
        Self {
            deprecated_query_param1: None,
            deprecated_query_param2: None,
            test2_request,
        }
    }

    /// Sets `deprecated_query_param1`.
    pub fn with_deprecated_query_param1(mut self, value: impl Into<String>) -> Self {
        self.deprecated_query_param1 = Some(value.into());
        self
    }

    /// Sets `deprecated_query_param2`.
    pub fn with_deprecated_query_param2(mut self, value: impl Into<String>) -> Self {
        self.deprecated_query_param2 = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-conflicts")]
/// OK
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GetPetOwnersResponseBody {
    /// A pet owner in the foo namespace
    #[serde(rename = "fooPetOwner")]
    pub foo_pet_owner: crate::models::shared::PetOwner,
    /// A pet owner in the bar namespace
    #[serde(rename = "barPetOwner")]
    pub bar_pet_owner: crate::models::shared::PetOwner,
}

#[cfg(feature = "namespace-tests-conflicts")]
impl GetPetOwnersResponseBody {
    /// Creates a value from its required fields.
    pub fn new(
        foo_pet_owner: crate::models::shared::PetOwner,
        bar_pet_owner: crate::models::shared::PetOwner,
    ) -> Self {
        Self {
            foo_pet_owner,
            bar_pet_owner,
        }
    }
}

/// The documented success responses of this operation.
#[derive(Debug)]
#[non_exhaustive]
pub enum ChatResponse {
    Status200ApplicationJson(crate::models::operations::ChatResponseBody),
    Status200TextEventStream(crate::stream::EventStream<crate::models::operations::ChatStream>),
}

/// The documented success responses of this operation.
#[derive(Debug)]
#[non_exhaustive]
pub enum RenderAssetResponse {
    Status200ApplicationJson(crate::models::shared::AssetResult),
    Status200TextEventStream(crate::stream::EventStream<crate::models::operations::AssetStream>),
}

/// The documented success responses of this operation.
#[derive(Debug)]
#[non_exhaustive]
pub enum GetAssetResponse {
    Status200ApplicationJson(crate::models::shared::AssetResult),
    Status200TextEventStream(
        crate::stream::EventStream<crate::models::operations::AssetStatusStream>,
    ),
}
