#![allow(unused_imports)]
#![allow(
    clippy::doc_lazy_continuation,
    clippy::large_enum_variant,
    clippy::disallowed_names
)]

use serde::{Deserialize, Serialize};

/// A not-so-long multi-line
/// error model description.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Error {
    pub error: String,
    pub code: i64,
}

impl Error {
    /// Creates a value from its required fields.
    pub fn new(error: impl Into<String>, code: impl Into<i64>) -> Self {
        Self {
            error: error.into(),
            code: code.into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct File {
    #[serde(rename = "fileName")]
    pub file_name: String,
    pub content: Vec<u8>,
}

impl File {
    /// Creates a value from its required fields.
    pub fn new(file_name: impl Into<String>, content: impl Into<Vec<u8>>) -> Self {
        Self {
            file_name: file_name.into(),
            content: content.into(),
        }
    }
}

/// An array field that contains nested form fields
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecursiveFormFieldArray {
    #[serde(rename = "type")]
    pub r#type: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// A form field schema that can be recursive - the array type variant contains an array of RecursiveFormField items.
    pub item_type: Box<crate::models::shared::RecursiveFormField>,
}

impl RecursiveFormFieldArray {
    /// Creates a value from its required fields.
    pub fn new(
        r#type: impl Into<String>,
        label: impl Into<String>,
        item_type: impl Into<Box<crate::models::shared::RecursiveFormField>>,
    ) -> Self {
        Self {
            r#type: r#type.into(),
            label: label.into(),
            required: None,
            item_type: item_type.into(),
        }
    }

    /// Sets `required`.
    pub fn with_required(mut self, value: impl Into<bool>) -> Self {
        self.required = Some(value.into());
        self
    }
}

/// A number field
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecursiveFormFieldNumber {
    #[serde(rename = "type")]
    pub r#type: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

impl RecursiveFormFieldNumber {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            label: label.into(),
            required: None,
        }
    }

    /// Sets `required`.
    pub fn with_required(mut self, value: impl Into<bool>) -> Self {
        self.required = Some(value.into());
        self
    }
}

/// A text field
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RecursiveFormFieldText {
    #[serde(rename = "type")]
    pub r#type: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

impl RecursiveFormFieldText {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            label: label.into(),
            required: None,
        }
    }

    /// Sets `required`.
    pub fn with_required(mut self, value: impl Into<bool>) -> Self {
        self.required = Some(value.into());
        self
    }
}

/// A form field schema that can be recursive - the array type variant contains an array of RecursiveFormField items.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum RecursiveFormField {
    RecursiveFormFieldText(crate::models::shared::RecursiveFormFieldText),
    RecursiveFormFieldNumber(crate::models::shared::RecursiveFormFieldNumber),
    RecursiveFormFieldArray(Box<crate::models::shared::RecursiveFormFieldArray>),
}

impl<'de> Deserialize<'de> for RecursiveFormField {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, RecursiveFormField)> = None;
        if let Ok(v) =
            serde_json::from_value::<crate::models::shared::RecursiveFormFieldText>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, RecursiveFormField::RecursiveFormFieldText(v)));
            }
        }
        if let Ok(v) =
            serde_json::from_value::<crate::models::shared::RecursiveFormFieldNumber>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, RecursiveFormField::RecursiveFormFieldNumber(v)));
            }
        }
        if let Ok(v) =
            serde_json::from_value::<crate::models::shared::RecursiveFormFieldArray>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((
                    score,
                    RecursiveFormField::RecursiveFormFieldArray(From::from(v)),
                ));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of RecursiveFormField",
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CircularUnion {
    MapOfCircularUnion(std::collections::HashMap<String, crate::models::shared::CircularUnion>),
    Str(String),
    Integer(i64),
    Boolean(bool),
    ArrayOfCircularUnion(Vec<crate::models::shared::CircularUnion>),
    Number(f64),
}

impl<'de> Deserialize<'de> for CircularUnion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, CircularUnion)> = None;
        if let Ok(v) = serde_json::from_value::<
            std::collections::HashMap<String, crate::models::shared::CircularUnion>,
        >(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, CircularUnion::MapOfCircularUnion(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<String>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, CircularUnion::Str(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<i64>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, CircularUnion::Integer(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<bool>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, CircularUnion::Boolean(v)));
            }
        }
        if let Ok(v) =
            serde_json::from_value::<Vec<crate::models::shared::CircularUnion>>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, CircularUnion::ArrayOfCircularUnion(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<f64>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, CircularUnion::Number(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of CircularUnion",
            )),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OneOfWithFactoredOutPropertiesSimpleObject {
    /// A string property.
    pub str: String,
    /// An extra property.
    #[serde(
        rename = "anExtraProperty",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub an_extra_property: Option<String>,
}

impl OneOfWithFactoredOutPropertiesSimpleObject {
    /// Creates a value from its required fields.
    pub fn new(str: impl Into<String>) -> Self {
        Self {
            str: str.into(),
            an_extra_property: None,
        }
    }

    /// Sets `an_extra_property`.
    pub fn with_an_extra_property(mut self, value: impl Into<String>) -> Self {
        self.an_extra_property = Some(value.into());
        self
    }
}

/// An integer enum property.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OneOfWithFactoredOutPropertiesIntEnum {
    First,
    Second,
    Third,
}

impl OneOfWithFactoredOutPropertiesIntEnum {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i64 {
        match self {
            OneOfWithFactoredOutPropertiesIntEnum::First => 1,
            OneOfWithFactoredOutPropertiesIntEnum::Second => 2,
            OneOfWithFactoredOutPropertiesIntEnum::Third => 3,
        }
    }
}

impl Serialize for OneOfWithFactoredOutPropertiesIntEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for OneOfWithFactoredOutPropertiesIntEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i64::deserialize(deserializer)? {
            1 => Ok(OneOfWithFactoredOutPropertiesIntEnum::First),
            2 => Ok(OneOfWithFactoredOutPropertiesIntEnum::Second),
            3 => Ok(OneOfWithFactoredOutPropertiesIntEnum::Third),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized OneOfWithFactoredOutPropertiesIntEnum value {}",
                other
            ))),
        }
    }
}

/// An int32 enum property.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OneOfWithFactoredOutPropertiesInt32Enum {
    FiftyFive,
    SixtyNine,
    OneHundredAndEightyOne,
}

impl OneOfWithFactoredOutPropertiesInt32Enum {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i32 {
        match self {
            OneOfWithFactoredOutPropertiesInt32Enum::FiftyFive => 55,
            OneOfWithFactoredOutPropertiesInt32Enum::SixtyNine => 69,
            OneOfWithFactoredOutPropertiesInt32Enum::OneHundredAndEightyOne => 181,
        }
    }
}

impl Serialize for OneOfWithFactoredOutPropertiesInt32Enum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for OneOfWithFactoredOutPropertiesInt32Enum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i32::deserialize(deserializer)? {
            55 => Ok(OneOfWithFactoredOutPropertiesInt32Enum::FiftyFive),
            69 => Ok(OneOfWithFactoredOutPropertiesInt32Enum::SixtyNine),
            181 => Ok(OneOfWithFactoredOutPropertiesInt32Enum::OneHundredAndEightyOne),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized OneOfWithFactoredOutPropertiesInt32Enum value {}",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum OneOfWithFactoredOutPropertiesAny {
    SimpleObject(crate::models::shared::SimpleObject),
    Str(String),
}

impl<'de> Deserialize<'de> for OneOfWithFactoredOutPropertiesAny {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, OneOfWithFactoredOutPropertiesAny)> = None;
        if let Ok(v) = serde_json::from_value::<crate::models::shared::SimpleObject>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, OneOfWithFactoredOutPropertiesAny::SimpleObject(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<String>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, OneOfWithFactoredOutPropertiesAny::Str(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of OneOfWithFactoredOutPropertiesAny",
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OneOfWithFactoredOutPropertiesNullableIntEnum {
    First,
    Second,
    Third,
}

impl OneOfWithFactoredOutPropertiesNullableIntEnum {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i64 {
        match self {
            OneOfWithFactoredOutPropertiesNullableIntEnum::First => 1,
            OneOfWithFactoredOutPropertiesNullableIntEnum::Second => 2,
            OneOfWithFactoredOutPropertiesNullableIntEnum::Third => 3,
        }
    }
}

impl Serialize for OneOfWithFactoredOutPropertiesNullableIntEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for OneOfWithFactoredOutPropertiesNullableIntEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i64::deserialize(deserializer)? {
            1 => Ok(OneOfWithFactoredOutPropertiesNullableIntEnum::First),
            2 => Ok(OneOfWithFactoredOutPropertiesNullableIntEnum::Second),
            3 => Ok(OneOfWithFactoredOutPropertiesNullableIntEnum::Third),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized OneOfWithFactoredOutPropertiesNullableIntEnum value {}",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OneOfWithFactoredOutPropertiesNullableStringEnum {
    #[serde(rename = "First")]
    First,
    #[serde(rename = "Second")]
    Second,
    #[serde(rename = "Third")]
    Third,
}

impl OneOfWithFactoredOutPropertiesNullableStringEnum {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            OneOfWithFactoredOutPropertiesNullableStringEnum::First => "First",
            OneOfWithFactoredOutPropertiesNullableStringEnum::Second => "Second",
            OneOfWithFactoredOutPropertiesNullableStringEnum::Third => "Third",
        }
    }
}

impl std::fmt::Display for OneOfWithFactoredOutPropertiesNullableStringEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for OneOfWithFactoredOutPropertiesNullableStringEnum {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for OneOfWithFactoredOutPropertiesNullableStringEnum {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "First" => Ok(OneOfWithFactoredOutPropertiesNullableStringEnum::First),
            "Second" => Ok(OneOfWithFactoredOutPropertiesNullableStringEnum::Second),
            "Third" => Ok(OneOfWithFactoredOutPropertiesNullableStringEnum::Third),
            other => Err(format!(
                "unrecognized OneOfWithFactoredOutPropertiesNullableStringEnum value {:?}",
                other
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OneOfWithFactoredOutPropertiesIcon {
    #[serde(rename = "tick")]
    Tick,
    #[serde(rename = "thumbs-up")]
    ThumbsUp,
    #[serde(rename = "fire")]
    Fire,
}

impl OneOfWithFactoredOutPropertiesIcon {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            OneOfWithFactoredOutPropertiesIcon::Tick => "tick",
            OneOfWithFactoredOutPropertiesIcon::ThumbsUp => "thumbs-up",
            OneOfWithFactoredOutPropertiesIcon::Fire => "fire",
        }
    }
}

impl std::fmt::Display for OneOfWithFactoredOutPropertiesIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for OneOfWithFactoredOutPropertiesIcon {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for OneOfWithFactoredOutPropertiesIcon {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "tick" => Ok(OneOfWithFactoredOutPropertiesIcon::Tick),
            "thumbs-up" => Ok(OneOfWithFactoredOutPropertiesIcon::ThumbsUp),
            "fire" => Ok(OneOfWithFactoredOutPropertiesIcon::Fire),
            other => Err(format!(
                "unrecognized OneOfWithFactoredOutPropertiesIcon value {:?}",
                other
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OneOfWithFactoredOutPropertiesHeroWidth {
    FourHundredAndEighty,
    SevenHundredAndTwenty,
    OneThousandAndEighty,
    /// A value this version of the SDK does not recognize.
    Unrecognized(i64),
}

impl OneOfWithFactoredOutPropertiesHeroWidth {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i64 {
        match self {
            OneOfWithFactoredOutPropertiesHeroWidth::FourHundredAndEighty => 480,
            OneOfWithFactoredOutPropertiesHeroWidth::SevenHundredAndTwenty => 720,
            OneOfWithFactoredOutPropertiesHeroWidth::OneThousandAndEighty => 1080,
            OneOfWithFactoredOutPropertiesHeroWidth::Unrecognized(value) => *value,
        }
    }
}

impl Serialize for OneOfWithFactoredOutPropertiesHeroWidth {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for OneOfWithFactoredOutPropertiesHeroWidth {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i64::deserialize(deserializer)? {
            480 => Ok(OneOfWithFactoredOutPropertiesHeroWidth::FourHundredAndEighty),
            720 => Ok(OneOfWithFactoredOutPropertiesHeroWidth::SevenHundredAndTwenty),
            1080 => Ok(OneOfWithFactoredOutPropertiesHeroWidth::OneThousandAndEighty),
            other => Ok(OneOfWithFactoredOutPropertiesHeroWidth::Unrecognized(other)),
        }
    }
}

/// A simple object that uses all our supported primitive types and enums and has optional properties.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OneOfWithFactoredOutPropertiesExhaustiveObject {
    /// A string property.
    pub str: String,
    /// A boolean property.
    pub bool: bool,
    /// An integer property.
    #[serde(rename = "int")]
    pub integer: i64,
    /// An int32 property.
    pub int32: i32,
    /// A number property.
    pub num: f64,
    /// A float32 property.
    pub float32: f32,
    #[serde(rename = "enumProp")]
    pub enum_prop: crate::models::shared::Enum,
    /// A date property.
    pub date: String,
    /// A date-time property.
    #[serde(rename = "dateTime")]
    pub date_time: String,
    /// An any property.
    pub anything: serde_json::Value,
    /// An optional string property.
    #[serde(rename = "strOpt", default, skip_serializing_if = "Option::is_none")]
    pub str_opt: Option<String>,
    /// An optional boolean property.
    #[serde(rename = "boolOpt", default, skip_serializing_if = "Option::is_none")]
    pub bool_opt: Option<bool>,
    /// An optional integer property will be null for tests.
    #[serde(
        rename = "intOptNull",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub int_opt_null: Option<i64>,
    /// An optional number property will be null for tests.
    #[serde(
        rename = "numOptNull",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub num_opt_null: Option<f64>,
    /// An integer enum property.
    #[serde(rename = "intEnum")]
    pub int_enum: crate::models::shared::OneOfWithFactoredOutPropertiesIntEnum,
    /// An int32 enum property.
    #[serde(rename = "int32Enum")]
    pub int32_enum: crate::models::shared::OneOfWithFactoredOutPropertiesInt32Enum,
    pub bigint: i64,
    #[serde(rename = "bigintStr", default, skip_serializing_if = "Option::is_none")]
    pub bigint_str: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimal: Option<f64>,
    #[serde(rename = "decimalStr")]
    pub decimal_str: String,
    pub obj: crate::models::shared::SimpleObject,
    pub map: std::collections::HashMap<String, crate::models::shared::SimpleObject>,
    pub arr: Vec<crate::models::shared::SimpleObject>,
    pub any: crate::models::shared::OneOfWithFactoredOutPropertiesAny,
    #[serde(rename = "type")]
    pub r#type: String,
    /// A property with dots.
    #[serde(
        rename = "some.property.with.dots",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub some_property_with_dots: Option<String>,
    #[serde(
        rename = "nullableIntEnum",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::utils::deserialize_some"
    )]
    pub nullable_int_enum:
        Option<Option<crate::models::shared::OneOfWithFactoredOutPropertiesNullableIntEnum>>,
    #[serde(rename = "nullableStringEnum")]
    pub nullable_string_enum:
        Option<crate::models::shared::OneOfWithFactoredOutPropertiesNullableStringEnum>,
    pub color: crate::models::shared::Color,
    pub icon: crate::models::shared::OneOfWithFactoredOutPropertiesIcon,
    #[serde(rename = "heroWidth", default, skip_serializing_if = "Option::is_none")]
    pub hero_width: Option<crate::models::shared::OneOfWithFactoredOutPropertiesHeroWidth>,
    /// An extra property.
    #[serde(
        rename = "anExtraProperty",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub an_extra_property: Option<String>,
}

impl OneOfWithFactoredOutPropertiesExhaustiveObject {
    /// Creates a value from its required fields.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        str: impl Into<String>,
        bool: impl Into<bool>,
        integer: impl Into<i64>,
        int32: impl Into<i32>,
        num: impl Into<f64>,
        float32: impl Into<f32>,
        enum_prop: impl Into<crate::models::shared::Enum>,
        date: impl Into<String>,
        date_time: impl Into<String>,
        anything: impl Into<serde_json::Value>,
        int_enum: impl Into<crate::models::shared::OneOfWithFactoredOutPropertiesIntEnum>,
        int32_enum: impl Into<crate::models::shared::OneOfWithFactoredOutPropertiesInt32Enum>,
        bigint: impl Into<i64>,
        decimal_str: impl Into<String>,
        obj: impl Into<crate::models::shared::SimpleObject>,
        map: impl Into<std::collections::HashMap<String, crate::models::shared::SimpleObject>>,
        arr: impl Into<Vec<crate::models::shared::SimpleObject>>,
        any: impl Into<crate::models::shared::OneOfWithFactoredOutPropertiesAny>,
        r#type: impl Into<String>,
        nullable_string_enum: impl Into<
            Option<crate::models::shared::OneOfWithFactoredOutPropertiesNullableStringEnum>,
        >,
        color: impl Into<crate::models::shared::Color>,
        icon: impl Into<crate::models::shared::OneOfWithFactoredOutPropertiesIcon>,
    ) -> Self {
        Self {
            str: str.into(),
            bool: bool.into(),
            integer: integer.into(),
            int32: int32.into(),
            num: num.into(),
            float32: float32.into(),
            enum_prop: enum_prop.into(),
            date: date.into(),
            date_time: date_time.into(),
            anything: anything.into(),
            str_opt: None,
            bool_opt: None,
            int_opt_null: None,
            num_opt_null: None,
            int_enum: int_enum.into(),
            int32_enum: int32_enum.into(),
            bigint: bigint.into(),
            bigint_str: None,
            decimal: None,
            decimal_str: decimal_str.into(),
            obj: obj.into(),
            map: map.into(),
            arr: arr.into(),
            any: any.into(),
            r#type: r#type.into(),
            some_property_with_dots: None,
            nullable_int_enum: None,
            nullable_string_enum: nullable_string_enum.into(),
            color: color.into(),
            icon: icon.into(),
            hero_width: None,
            an_extra_property: None,
        }
    }

    /// Sets `str_opt`.
    pub fn with_str_opt(mut self, value: impl Into<String>) -> Self {
        self.str_opt = Some(value.into());
        self
    }

    /// Sets `bool_opt`.
    pub fn with_bool_opt(mut self, value: impl Into<bool>) -> Self {
        self.bool_opt = Some(value.into());
        self
    }

    /// Sets `int_opt_null`.
    pub fn with_int_opt_null(mut self, value: impl Into<i64>) -> Self {
        self.int_opt_null = Some(value.into());
        self
    }

    /// Sets `num_opt_null`.
    pub fn with_num_opt_null(mut self, value: impl Into<f64>) -> Self {
        self.num_opt_null = Some(value.into());
        self
    }

    /// Sets `bigint_str`.
    pub fn with_bigint_str(mut self, value: impl Into<String>) -> Self {
        self.bigint_str = Some(value.into());
        self
    }

    /// Sets `decimal`.
    pub fn with_decimal(mut self, value: impl Into<f64>) -> Self {
        self.decimal = Some(value.into());
        self
    }

    /// Sets `some_property_with_dots`.
    pub fn with_some_property_with_dots(mut self, value: impl Into<String>) -> Self {
        self.some_property_with_dots = Some(value.into());
        self
    }

    /// Sets `nullable_int_enum`.
    pub fn with_nullable_int_enum(
        mut self,
        value: impl Into<crate::models::shared::OneOfWithFactoredOutPropertiesNullableIntEnum>,
    ) -> Self {
        self.nullable_int_enum = Some(Some(value.into()));
        self
    }

    /// Sends `nullable_int_enum` as an explicit null.
    pub fn with_null_nullable_int_enum(mut self) -> Self {
        self.nullable_int_enum = Some(None);
        self
    }

    /// Sets `hero_width`.
    pub fn with_hero_width(
        mut self,
        value: impl Into<crate::models::shared::OneOfWithFactoredOutPropertiesHeroWidth>,
    ) -> Self {
        self.hero_width = Some(value.into());
        self
    }

    /// Sets `an_extra_property`.
    pub fn with_an_extra_property(mut self, value: impl Into<String>) -> Self {
        self.an_extra_property = Some(value.into());
        self
    }
}

/// A union of two types with factored out properties.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum OneOfWithFactoredOutProperties {
    OneOfWithFactoredOutPropertiesExhaustiveObject(
        crate::models::shared::OneOfWithFactoredOutPropertiesExhaustiveObject,
    ),
    OneOfWithFactoredOutPropertiesSimpleObject(
        crate::models::shared::OneOfWithFactoredOutPropertiesSimpleObject,
    ),
}

impl<'de> Deserialize<'de> for OneOfWithFactoredOutProperties {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, OneOfWithFactoredOutProperties)> = None;
        if let Ok(v) = serde_json::from_value::<
            crate::models::shared::OneOfWithFactoredOutPropertiesExhaustiveObject,
        >(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((
                    score,
                    OneOfWithFactoredOutProperties::OneOfWithFactoredOutPropertiesExhaustiveObject(
                        v,
                    ),
                ));
            }
        }
        if let Ok(v) = serde_json::from_value::<
            crate::models::shared::OneOfWithFactoredOutPropertiesSimpleObject,
        >(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((
                    score,
                    OneOfWithFactoredOutProperties::OneOfWithFactoredOutPropertiesSimpleObject(v),
                ));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of OneOfWithFactoredOutProperties",
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Color {
    #[serde(rename = "red")]
    Red,
    #[serde(rename = "green")]
    Green,
    #[serde(rename = "blue")]
    Blue,
    /// A value this version of the SDK does not recognize.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Color {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            Color::Red => "red",
            Color::Green => "green",
            Color::Blue => "blue",
            Color::Unrecognized(value) => value,
        }
    }
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Color {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<&str> for Color {
    fn from(value: &str) -> Self {
        match value {
            "red" => Color::Red,
            "green" => Color::Green,
            "blue" => Color::Blue,
            other => Color::Unrecognized(other.to_owned()),
        }
    }
}

impl From<String> for Color {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimpleObject {
    /// A string property.
    pub str: String,
}

impl SimpleObject {
    /// Creates a value from its required fields.
    pub fn new(str: impl Into<String>) -> Self {
        Self { str: str.into() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Enum {
    #[serde(rename = "First")]
    First,
    #[serde(rename = "Second")]
    Second,
    #[serde(rename = "Ex-aequo")]
    ThirdA,
    #[serde(rename = "Ex.aequo")]
    ThirdB,
}

impl Enum {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            Enum::First => "First",
            Enum::Second => "Second",
            Enum::ThirdA => "Ex-aequo",
            Enum::ThirdB => "Ex.aequo",
        }
    }
}

impl std::fmt::Display for Enum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Enum {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for Enum {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "First" => Ok(Enum::First),
            "Second" => Ok(Enum::Second),
            "Ex-aequo" => Ok(Enum::ThirdA),
            "Ex.aequo" => Ok(Enum::ThirdB),
            other => Err(format!("unrecognized Enum value {:?}", other)),
        }
    }
}

/// An integer enum property.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IntEnum {
    First,
    Second,
    Third,
}

impl IntEnum {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i64 {
        match self {
            IntEnum::First => 1,
            IntEnum::Second => 2,
            IntEnum::Third => 3,
        }
    }
}

impl Serialize for IntEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for IntEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i64::deserialize(deserializer)? {
            1 => Ok(IntEnum::First),
            2 => Ok(IntEnum::Second),
            3 => Ok(IntEnum::Third),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized IntEnum value {}",
                other
            ))),
        }
    }
}

/// An int32 enum property.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Int32Enum {
    FiftyFive,
    SixtyNine,
    OneHundredAndEightyOne,
}

impl Int32Enum {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i32 {
        match self {
            Int32Enum::FiftyFive => 55,
            Int32Enum::SixtyNine => 69,
            Int32Enum::OneHundredAndEightyOne => 181,
        }
    }
}

impl Serialize for Int32Enum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Int32Enum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i32::deserialize(deserializer)? {
            55 => Ok(Int32Enum::FiftyFive),
            69 => Ok(Int32Enum::SixtyNine),
            181 => Ok(Int32Enum::OneHundredAndEightyOne),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized Int32Enum value {}",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Any {
    SimpleObject(crate::models::shared::SimpleObject),
    Str(String),
}

impl<'de> Deserialize<'de> for Any {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, Any)> = None;
        if let Ok(v) = serde_json::from_value::<crate::models::shared::SimpleObject>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, Any::SimpleObject(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<String>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, Any::Str(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of Any",
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NullableIntEnum {
    First,
    Second,
    Third,
}

impl NullableIntEnum {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i64 {
        match self {
            NullableIntEnum::First => 1,
            NullableIntEnum::Second => 2,
            NullableIntEnum::Third => 3,
        }
    }
}

impl Serialize for NullableIntEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for NullableIntEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i64::deserialize(deserializer)? {
            1 => Ok(NullableIntEnum::First),
            2 => Ok(NullableIntEnum::Second),
            3 => Ok(NullableIntEnum::Third),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized NullableIntEnum value {}",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum NullableStringEnum {
    #[serde(rename = "First")]
    First,
    #[serde(rename = "Second")]
    Second,
    #[serde(rename = "Third")]
    Third,
}

impl NullableStringEnum {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            NullableStringEnum::First => "First",
            NullableStringEnum::Second => "Second",
            NullableStringEnum::Third => "Third",
        }
    }
}

impl std::fmt::Display for NullableStringEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for NullableStringEnum {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for NullableStringEnum {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "First" => Ok(NullableStringEnum::First),
            "Second" => Ok(NullableStringEnum::Second),
            "Third" => Ok(NullableStringEnum::Third),
            other => Err(format!("unrecognized NullableStringEnum value {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Icon {
    #[serde(rename = "tick")]
    Tick,
    #[serde(rename = "thumbs-up")]
    ThumbsUp,
    #[serde(rename = "fire")]
    Fire,
}

impl Icon {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            Icon::Tick => "tick",
            Icon::ThumbsUp => "thumbs-up",
            Icon::Fire => "fire",
        }
    }
}

impl std::fmt::Display for Icon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Icon {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for Icon {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "tick" => Ok(Icon::Tick),
            "thumbs-up" => Ok(Icon::ThumbsUp),
            "fire" => Ok(Icon::Fire),
            other => Err(format!("unrecognized Icon value {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HeroWidth {
    FourHundredAndEighty,
    SevenHundredAndTwenty,
    OneThousandAndEighty,
    /// A value this version of the SDK does not recognize.
    Unrecognized(i64),
}

impl HeroWidth {
    /// The value sent to and received from the API.
    pub fn value(&self) -> i64 {
        match self {
            HeroWidth::FourHundredAndEighty => 480,
            HeroWidth::SevenHundredAndTwenty => 720,
            HeroWidth::OneThousandAndEighty => 1080,
            HeroWidth::Unrecognized(value) => *value,
        }
    }
}

impl Serialize for HeroWidth {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for HeroWidth {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match i64::deserialize(deserializer)? {
            480 => Ok(HeroWidth::FourHundredAndEighty),
            720 => Ok(HeroWidth::SevenHundredAndTwenty),
            1080 => Ok(HeroWidth::OneThousandAndEighty),
            other => Ok(HeroWidth::Unrecognized(other)),
        }
    }
}

/// A simple object that uses all our supported primitive types and enums and has optional properties.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExhaustiveObject {
    /// A string property.
    pub str: String,
    /// A boolean property.
    pub bool: bool,
    /// An integer property.
    #[serde(rename = "int")]
    pub integer: i64,
    /// An int32 property.
    pub int32: i32,
    /// A number property.
    pub num: f64,
    /// A float32 property.
    pub float32: f32,
    #[serde(rename = "enumProp")]
    pub enum_prop: crate::models::shared::Enum,
    /// A date property.
    pub date: String,
    /// A date-time property.
    #[serde(rename = "dateTime")]
    pub date_time: String,
    /// An any property.
    pub anything: serde_json::Value,
    /// An optional string property.
    #[serde(rename = "strOpt", default, skip_serializing_if = "Option::is_none")]
    pub str_opt: Option<String>,
    /// An optional boolean property.
    #[serde(rename = "boolOpt", default, skip_serializing_if = "Option::is_none")]
    pub bool_opt: Option<bool>,
    /// An optional integer property will be null for tests.
    #[serde(
        rename = "intOptNull",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub int_opt_null: Option<i64>,
    /// An optional number property will be null for tests.
    #[serde(
        rename = "numOptNull",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub num_opt_null: Option<f64>,
    /// An integer enum property.
    #[serde(rename = "intEnum")]
    pub int_enum: crate::models::shared::IntEnum,
    /// An int32 enum property.
    #[serde(rename = "int32Enum")]
    pub int32_enum: crate::models::shared::Int32Enum,
    pub bigint: i64,
    #[serde(rename = "bigintStr", default, skip_serializing_if = "Option::is_none")]
    pub bigint_str: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimal: Option<f64>,
    #[serde(rename = "decimalStr")]
    pub decimal_str: String,
    pub obj: crate::models::shared::SimpleObject,
    pub map: std::collections::HashMap<String, crate::models::shared::SimpleObject>,
    pub arr: Vec<crate::models::shared::SimpleObject>,
    pub any: crate::models::shared::Any,
    #[serde(rename = "type")]
    pub r#type: String,
    /// A property with dots.
    #[serde(
        rename = "some.property.with.dots",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub some_property_with_dots: Option<String>,
    #[serde(
        rename = "nullableIntEnum",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::utils::deserialize_some"
    )]
    pub nullable_int_enum: Option<Option<crate::models::shared::NullableIntEnum>>,
    #[serde(rename = "nullableStringEnum")]
    pub nullable_string_enum: Option<crate::models::shared::NullableStringEnum>,
    pub color: crate::models::shared::Color,
    pub icon: crate::models::shared::Icon,
    #[serde(rename = "heroWidth", default, skip_serializing_if = "Option::is_none")]
    pub hero_width: Option<crate::models::shared::HeroWidth>,
}

impl ExhaustiveObject {
    /// Creates a value from its required fields.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        str: impl Into<String>,
        bool: impl Into<bool>,
        integer: impl Into<i64>,
        int32: impl Into<i32>,
        num: impl Into<f64>,
        float32: impl Into<f32>,
        enum_prop: impl Into<crate::models::shared::Enum>,
        date: impl Into<String>,
        date_time: impl Into<String>,
        anything: impl Into<serde_json::Value>,
        int_enum: impl Into<crate::models::shared::IntEnum>,
        int32_enum: impl Into<crate::models::shared::Int32Enum>,
        bigint: impl Into<i64>,
        decimal_str: impl Into<String>,
        obj: impl Into<crate::models::shared::SimpleObject>,
        map: impl Into<std::collections::HashMap<String, crate::models::shared::SimpleObject>>,
        arr: impl Into<Vec<crate::models::shared::SimpleObject>>,
        any: impl Into<crate::models::shared::Any>,
        r#type: impl Into<String>,
        nullable_string_enum: impl Into<Option<crate::models::shared::NullableStringEnum>>,
        color: impl Into<crate::models::shared::Color>,
        icon: impl Into<crate::models::shared::Icon>,
    ) -> Self {
        Self {
            str: str.into(),
            bool: bool.into(),
            integer: integer.into(),
            int32: int32.into(),
            num: num.into(),
            float32: float32.into(),
            enum_prop: enum_prop.into(),
            date: date.into(),
            date_time: date_time.into(),
            anything: anything.into(),
            str_opt: None,
            bool_opt: None,
            int_opt_null: None,
            num_opt_null: None,
            int_enum: int_enum.into(),
            int32_enum: int32_enum.into(),
            bigint: bigint.into(),
            bigint_str: None,
            decimal: None,
            decimal_str: decimal_str.into(),
            obj: obj.into(),
            map: map.into(),
            arr: arr.into(),
            any: any.into(),
            r#type: r#type.into(),
            some_property_with_dots: None,
            nullable_int_enum: None,
            nullable_string_enum: nullable_string_enum.into(),
            color: color.into(),
            icon: icon.into(),
            hero_width: None,
        }
    }

    /// Sets `str_opt`.
    pub fn with_str_opt(mut self, value: impl Into<String>) -> Self {
        self.str_opt = Some(value.into());
        self
    }

    /// Sets `bool_opt`.
    pub fn with_bool_opt(mut self, value: impl Into<bool>) -> Self {
        self.bool_opt = Some(value.into());
        self
    }

    /// Sets `int_opt_null`.
    pub fn with_int_opt_null(mut self, value: impl Into<i64>) -> Self {
        self.int_opt_null = Some(value.into());
        self
    }

    /// Sets `num_opt_null`.
    pub fn with_num_opt_null(mut self, value: impl Into<f64>) -> Self {
        self.num_opt_null = Some(value.into());
        self
    }

    /// Sets `bigint_str`.
    pub fn with_bigint_str(mut self, value: impl Into<String>) -> Self {
        self.bigint_str = Some(value.into());
        self
    }

    /// Sets `decimal`.
    pub fn with_decimal(mut self, value: impl Into<f64>) -> Self {
        self.decimal = Some(value.into());
        self
    }

    /// Sets `some_property_with_dots`.
    pub fn with_some_property_with_dots(mut self, value: impl Into<String>) -> Self {
        self.some_property_with_dots = Some(value.into());
        self
    }

    /// Sets `nullable_int_enum`.
    pub fn with_nullable_int_enum(
        mut self,
        value: impl Into<crate::models::shared::NullableIntEnum>,
    ) -> Self {
        self.nullable_int_enum = Some(Some(value.into()));
        self
    }

    /// Sends `nullable_int_enum` as an explicit null.
    pub fn with_null_nullable_int_enum(mut self) -> Self {
        self.nullable_int_enum = Some(None);
        self
    }

    /// Sets `hero_width`.
    pub fn with_hero_width(mut self, value: impl Into<crate::models::shared::HeroWidth>) -> Self {
        self.hero_width = Some(value.into());
        self
    }
}

/// An error of type one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ErrorType1 {
    /// Error code
    pub code: String,
    pub error: String,
    /// Error message
    pub message: i64,
}

impl ErrorType1 {
    /// Creates a value from its required fields.
    pub fn new(code: impl Into<String>, error: impl Into<String>, message: impl Into<i64>) -> Self {
        Self {
            code: code.into(),
            error: error.into(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ErrorType2Error {
    pub message: String,
}

impl ErrorType2Error {
    /// Creates a value from its required fields.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ErrorType2 {
    pub error: crate::models::shared::ErrorType2Error,
}

impl ErrorType2 {
    /// Creates a value from its required fields.
    pub fn new(error: impl Into<crate::models::shared::ErrorType2Error>) -> Self {
        Self {
            error: error.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Tag {
    #[serde(rename = "tag1")]
    Tag1,
}

impl Tag {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            Tag::Tag1 => "tag1",
        }
    }
}

impl std::fmt::Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Tag {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for Tag {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "tag1" => Ok(Tag::Tag1),
            other => Err(format!("unrecognized Tag value {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaggedError1 {
    pub tag: crate::models::shared::Tag,
    pub error: String,
    pub message: String,
}

impl TaggedError1 {
    /// Creates a value from its required fields.
    pub fn new(
        tag: impl Into<crate::models::shared::Tag>,
        error: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            tag: tag.into(),
            error: error.into(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaggedError2Error {
    pub message: String,
}

impl TaggedError2Error {
    /// Creates a value from its required fields.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaggedError2 {
    pub tag: String,
    pub error: crate::models::shared::TaggedError2Error,
}

impl TaggedError2 {
    /// Creates a value from its required fields.
    pub fn new(
        tag: impl Into<String>,
        error: impl Into<crate::models::shared::TaggedError2Error>,
    ) -> Self {
        Self {
            tag: tag.into(),
            error: error.into(),
        }
    }
}

/// A discriminated union of shape types
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Shape {
    Circle(crate::models::shared::Circle),
    Rectangle(crate::models::shared::Rectangle),
}

impl<'de> Deserialize<'de> for Shape {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let tag = value
            .get("type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        match tag.as_str() {
            "circle" => serde_json::from_value::<crate::models::shared::Circle>(value)
                .map(Shape::Circle)
                .map_err(serde::de::Error::custom),
            "rectangle" => serde_json::from_value::<crate::models::shared::Rectangle>(value)
                .map(Shape::Rectangle)
                .map_err(serde::de::Error::custom),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized {} value {:?}",
                "type", other
            ))),
        }
    }
}

/// A circle shape
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Circle {
    /// Shape type discriminator
    #[serde(rename = "type")]
    pub r#type: String,
    /// The radius of the circle
    pub radius: f64,
    /// Optional color of the circle
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

impl Circle {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>, radius: impl Into<f64>) -> Self {
        Self {
            r#type: r#type.into(),
            radius: radius.into(),
            color: None,
        }
    }

    /// Sets `color`.
    pub fn with_color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }
}

/// A rectangle shape
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Rectangle {
    /// Shape type discriminator
    #[serde(rename = "type")]
    pub r#type: String,
    /// The width of the rectangle
    pub width: f64,
    /// The height of the rectangle
    pub height: f64,
    /// Optional color of the rectangle
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

impl Rectangle {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>, width: impl Into<f64>, height: impl Into<f64>) -> Self {
        Self {
            r#type: r#type.into(),
            width: width.into(),
            height: height.into(),
            color: None,
        }
    }

    /// Sets `color`.
    pub fn with_color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }
}

/// Request body with a discriminated union shape field
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShapeRequest {
    /// Name for the shape
    pub name: String,
    /// A discriminated union of shape types
    pub shape: crate::models::shared::Shape,
    /// Optional description
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl ShapeRequest {
    /// Creates a value from its required fields.
    pub fn new(name: impl Into<String>, shape: impl Into<crate::models::shared::Shape>) -> Self {
        Self {
            name: name.into(),
            shape: shape.into(),
            description: None,
        }
    }

    /// Sets `description`.
    pub fn with_description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct User {
    pub id: String,
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<crate::models::shared::Gender>,
    #[serde(
        rename = "associatedIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub associated_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<crate::models::shared::Metadata>,
    /// A metadata object with additionalProperties true (any type) - should be flattened
    #[serde(
        rename = "metadataAny",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_any: Option<crate::models::shared::MetadataAny>,
}

impl User {
    /// Creates a value from its required fields.
    pub fn new(id: impl Into<String>, email: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            email: email.into(),
            first_name: None,
            last_name: None,
            age: None,
            postal_code: None,
            gender: None,
            associated_ids: None,
            metadata: None,
            metadata_any: None,
        }
    }

    /// Sets `first_name`.
    pub fn with_first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    /// Sets `last_name`.
    pub fn with_last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// Sets `age`.
    pub fn with_age(mut self, value: impl Into<f64>) -> Self {
        self.age = Some(value.into());
        self
    }

    /// Sets `postal_code`.
    pub fn with_postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    /// Sets `gender`.
    pub fn with_gender(mut self, value: impl Into<crate::models::shared::Gender>) -> Self {
        self.gender = Some(value.into());
        self
    }

    /// Sets `associated_ids`.
    pub fn with_associated_ids(mut self, value: impl Into<Vec<String>>) -> Self {
        self.associated_ids = Some(value.into());
        self
    }

    /// Sets `metadata`.
    pub fn with_metadata(mut self, value: impl Into<crate::models::shared::Metadata>) -> Self {
        self.metadata = Some(value.into());
        self
    }

    /// Sets `metadata_any`.
    pub fn with_metadata_any(
        mut self,
        value: impl Into<crate::models::shared::MetadataAny>,
    ) -> Self {
        self.metadata_any = Some(value.into());
        self
    }
}

/// A metadata object with additionalProperties true (any type) - should be flattened
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MetadataAny {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::HashMap<String, serde_json::Value>,
}

impl MetadataAny {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            notes: None,
            additional_properties: Default::default(),
        }
    }

    /// Sets `notes`.
    pub fn with_notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Metadata {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allergies: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::HashMap<String, String>,
}

impl Metadata {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            allergies: None,
            additional_properties: Default::default(),
        }
    }

    /// Sets `allergies`.
    pub fn with_allergies(mut self, value: impl Into<String>) -> Self {
        self.allergies = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Gender {
    #[serde(rename = "male")]
    Male,
    #[serde(rename = "female")]
    Female,
    #[serde(rename = "other")]
    Other,
}

impl Gender {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            Gender::Male => "male",
            Gender::Female => "female",
            Gender::Other => "other",
        }
    }
}

impl std::fmt::Display for Gender {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Gender {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for Gender {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "male" => Ok(Gender::Male),
            "female" => Ok(Gender::Female),
            "other" => Ok(Gender::Other),
            other => Err(format!("unrecognized Gender value {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BaseUser {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<crate::models::shared::Gender>,
    #[serde(
        rename = "associatedIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub associated_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<crate::models::shared::Metadata>,
    /// A metadata object with additionalProperties true (any type) - should be flattened
    #[serde(
        rename = "metadataAny",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub metadata_any: Option<crate::models::shared::MetadataAny>,
}

impl BaseUser {
    /// Creates a value from its required fields.
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            id: None,
            email: email.into(),
            first_name: None,
            last_name: None,
            age: None,
            postal_code: None,
            gender: None,
            associated_ids: None,
            metadata: None,
            metadata_any: None,
        }
    }

    /// Sets `id`.
    pub fn with_id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Sets `first_name`.
    pub fn with_first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    /// Sets `last_name`.
    pub fn with_last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// Sets `age`.
    pub fn with_age(mut self, value: impl Into<f64>) -> Self {
        self.age = Some(value.into());
        self
    }

    /// Sets `postal_code`.
    pub fn with_postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    /// Sets `gender`.
    pub fn with_gender(mut self, value: impl Into<crate::models::shared::Gender>) -> Self {
        self.gender = Some(value.into());
        self
    }

    /// Sets `associated_ids`.
    pub fn with_associated_ids(mut self, value: impl Into<Vec<String>>) -> Self {
        self.associated_ids = Some(value.into());
        self
    }

    /// Sets `metadata`.
    pub fn with_metadata(mut self, value: impl Into<crate::models::shared::Metadata>) -> Self {
        self.metadata = Some(value.into());
        self
    }

    /// Sets `metadata_any`.
    pub fn with_metadata_any(
        mut self,
        value: impl Into<crate::models::shared::MetadataAny>,
    ) -> Self {
        self.metadata_any = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatModelRequest {
    /// Model to use
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub prompt: String,
    /// Stream events as they arrive
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    /// Maximum number of tokens to generate
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i64>,
    /// Sampling temperature
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
}

impl ChatModelRequest {
    /// Creates a value from its required fields.
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            model: None,
            prompt: prompt.into(),
            stream: None,
            max_tokens: None,
            temperature: None,
        }
    }

    /// Sets `model`.
    pub fn with_model(mut self, value: impl Into<String>) -> Self {
        self.model = Some(value.into());
        self
    }

    /// Sets `stream`.
    pub fn with_stream(mut self, value: impl Into<bool>) -> Self {
        self.stream = Some(value.into());
        self
    }

    /// Sets `max_tokens`.
    pub fn with_max_tokens(mut self, value: impl Into<i64>) -> Self {
        self.max_tokens = Some(value.into());
        self
    }

    /// Sets `temperature`.
    pub fn with_temperature(mut self, value: impl Into<f64>) -> Self {
        self.temperature = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ChatAgentRequest {
    pub agent: String,
    pub prompt: String,
    /// Stream events as they arrive
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    /// Maximum number of tokens to generate
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i64>,
    /// Sampling temperature
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
}

impl ChatAgentRequest {
    /// Creates a value from its required fields.
    pub fn new(agent: impl Into<String>, prompt: impl Into<String>) -> Self {
        Self {
            agent: agent.into(),
            prompt: prompt.into(),
            stream: None,
            max_tokens: None,
            temperature: None,
        }
    }

    /// Sets `stream`.
    pub fn with_stream(mut self, value: impl Into<bool>) -> Self {
        self.stream = Some(value.into());
        self
    }

    /// Sets `max_tokens`.
    pub fn with_max_tokens(mut self, value: impl Into<i64>) -> Self {
        self.max_tokens = Some(value.into());
        self
    }

    /// Sets `temperature`.
    pub fn with_temperature(mut self, value: impl Into<f64>) -> Self {
        self.temperature = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MyObject {
    #[serde(flatten)]
    pub additional_properties: std::collections::HashMap<String, serde_json::Value>,
}

impl MyObject {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            additional_properties: Default::default(),
        }
    }
}

/// A union demonstrating title and x-speakeasy-name-override on primitive types
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SomeUnion {
    Str(String),
    MyObject(crate::models::shared::MyObject),
    Boolean(bool),
}

impl<'de> Deserialize<'de> for SomeUnion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, SomeUnion)> = None;
        if let Ok(v) = serde_json::from_value::<String>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, SomeUnion::Str(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<crate::models::shared::MyObject>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, SomeUnion::MyObject(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<bool>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, SomeUnion::Boolean(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of SomeUnion",
            )),
        }
    }
}

/// An error response with an empty object schema
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FailedResponse {
    #[serde(flatten)]
    pub additional_properties: std::collections::HashMap<String, serde_json::Value>,
}

impl FailedResponse {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            additional_properties: Default::default(),
        }
    }
}

/// A string with {{ double braces }} and { single braces }
/// and \{\{ escaped curlies \}\} and `backticks`.
/// and \`escaped backticks\` and double slashes\\
/// and 'single quotes' and "double quotes".
/// and  \'escaped single quotes\' and \"escaped double quotes\".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TemplateBracesTest {
    /// A string with {{ double braces }} and { single braces }
    /// and \{\{ escaped curlies \}\} and `backticks`.
    /// and \`escaped backticks\` and double slashes\\
    /// and 'single quotes' and "double quotes".
    /// and  \'escaped single quotes\' and \"escaped double quotes\".
    #[serde(
        rename = "fieldWithBracesInDescription",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub field_with_braces_in_description: Option<String>,
    #[serde(
        rename = "fieldWithBracesInDefault",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub field_with_braces_in_default: Option<String>,
    #[serde(
        rename = "fieldWithBracesInConst",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub field_with_braces_in_const: Option<String>,
    #[serde(
        rename = "fieldWithBracesInTitle",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub field_with_braces_in_title: Option<String>,
    #[serde(
        rename = "fieldWithBracesInExample",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub field_with_braces_in_example: Option<String>,
}

impl TemplateBracesTest {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            field_with_braces_in_description: None,
            field_with_braces_in_default: None,
            field_with_braces_in_const: None,
            field_with_braces_in_title: None,
            field_with_braces_in_example: None,
        }
    }

    /// Sets `field_with_braces_in_description`.
    pub fn with_field_with_braces_in_description(mut self, value: impl Into<String>) -> Self {
        self.field_with_braces_in_description = Some(value.into());
        self
    }

    /// Sets `field_with_braces_in_default`.
    pub fn with_field_with_braces_in_default(mut self, value: impl Into<String>) -> Self {
        self.field_with_braces_in_default = Some(value.into());
        self
    }

    /// Sets `field_with_braces_in_const`.
    pub fn with_field_with_braces_in_const(mut self, value: impl Into<String>) -> Self {
        self.field_with_braces_in_const = Some(value.into());
        self
    }

    /// Sets `field_with_braces_in_title`.
    pub fn with_field_with_braces_in_title(mut self, value: impl Into<String>) -> Self {
        self.field_with_braces_in_title = Some(value.into());
        self
    }

    /// Sets `field_with_braces_in_example`.
    pub fn with_field_with_braces_in_example(mut self, value: impl Into<String>) -> Self {
        self.field_with_braces_in_example = Some(value.into());
        self
    }
}

/// A task response containing deeply nested structures with string-encoded integers
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaskResponse {
    /// A task object with nested policy
    pub task: crate::models::shared::ReviewTask,
}

impl TaskResponse {
    /// Creates a value from its required fields.
    pub fn new(task: impl Into<crate::models::shared::ReviewTask>) -> Self {
        Self { task: task.into() }
    }
}

/// A task object with nested policy
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReviewTask {
    pub id: String,
    pub name: String,
    /// A policy object with steps
    pub policy: crate::models::shared::McpPolicy,
}

impl ReviewTask {
    /// Creates a value from its required fields.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        policy: impl Into<crate::models::shared::McpPolicy>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            policy: policy.into(),
        }
    }
}

/// A policy object with steps
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct McpPolicy {
    #[serde(rename = "policyId")]
    pub policy_id: String,
    pub steps: Vec<crate::models::shared::PolicyStep>,
}

impl McpPolicy {
    /// Creates a value from its required fields.
    pub fn new(
        policy_id: impl Into<String>,
        steps: impl Into<Vec<crate::models::shared::PolicyStep>>,
    ) -> Self {
        Self {
            policy_id: policy_id.into(),
            steps: steps.into(),
        }
    }
}

/// A step in the policy
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PolicyStep {
    #[serde(rename = "stepId")]
    pub step_id: String,
    /// Approval configuration with escalation
    pub approval: crate::models::shared::ApprovalConfig,
}

impl PolicyStep {
    /// Creates a value from its required fields.
    pub fn new(
        step_id: impl Into<String>,
        approval: impl Into<crate::models::shared::ApprovalConfig>,
    ) -> Self {
        Self {
            step_id: step_id.into(),
            approval: approval.into(),
        }
    }
}

/// Approval configuration with escalation
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApprovalConfig {
    pub approvers: Vec<String>,
    /// Escalation configuration with string-encoded integer expiration
    pub escalation: crate::models::shared::Escalation,
}

impl ApprovalConfig {
    /// Creates a value from its required fields.
    pub fn new(
        approvers: impl Into<Vec<String>>,
        escalation: impl Into<crate::models::shared::Escalation>,
    ) -> Self {
        Self {
            approvers: approvers.into(),
            escalation: escalation.into(),
        }
    }
}

/// Escalation configuration with string-encoded integer expiration
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Escalation {
    pub enabled: bool,
    /// Expiration in seconds, encoded as a string in the API response
    pub expiration: String,
    #[serde(rename = "fallbackApprovers")]
    pub fallback_approvers: Vec<String>,
}

impl Escalation {
    /// Creates a value from its required fields.
    pub fn new(
        enabled: impl Into<bool>,
        expiration: impl Into<String>,
        fallback_approvers: impl Into<Vec<String>>,
    ) -> Self {
        Self {
            enabled: enabled.into(),
            expiration: expiration.into(),
            fallback_approvers: fallback_approvers.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Status {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "requires_action")]
    RequiresAction,
}

impl Status {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            Status::InProgress => "in_progress",
            Status::Completed => "completed",
            Status::Failed => "failed",
            Status::RequiresAction => "requires_action",
        }
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for Status {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for Status {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "in_progress" => Ok(Status::InProgress),
            "completed" => Ok(Status::Completed),
            "failed" => Ok(Status::Failed),
            "requires_action" => Ok(Status::RequiresAction),
            other => Err(format!("unrecognized Status value {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Step {
    AssetNoteStep(crate::models::shared::AssetNoteStep),
    AssetOutputStep(crate::models::shared::AssetOutputStep),
}

impl<'de> Deserialize<'de> for Step {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, Step)> = None;
        if let Ok(v) = serde_json::from_value::<crate::models::shared::AssetNoteStep>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, Step::AssetNoteStep(v)));
            }
        }
        if let Ok(v) =
            serde_json::from_value::<crate::models::shared::AssetOutputStep>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, Step::AssetOutputStep(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of Step",
            )),
        }
    }
}

/// The result of a render request.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<crate::models::shared::Status>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<crate::models::shared::Step>>,
}

impl AssetResult {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            id: None,
            status: None,
            steps: None,
        }
    }

    /// Sets `id`.
    pub fn with_id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Sets `status`.
    pub fn with_status(mut self, value: impl Into<crate::models::shared::Status>) -> Self {
        self.status = Some(value.into());
        self
    }

    /// Sets `steps`.
    pub fn with_steps(mut self, value: impl Into<Vec<crate::models::shared::Step>>) -> Self {
        self.steps = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetNoteStep {
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl AssetNoteStep {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            text: None,
        }
    }

    /// Sets `text`.
    pub fn with_text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Content {
    AssetTextBlock(crate::models::shared::AssetTextBlock),
    AssetImageBlock(crate::models::shared::AssetImageBlock),
}

impl<'de> Deserialize<'de> for Content {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, Content)> = None;
        if let Ok(v) =
            serde_json::from_value::<crate::models::shared::AssetTextBlock>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, Content::AssetTextBlock(v)));
            }
        }
        if let Ok(v) =
            serde_json::from_value::<crate::models::shared::AssetImageBlock>(value.clone())
        {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, Content::AssetImageBlock(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of Content",
            )),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetOutputStep {
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<crate::models::shared::Content>>,
}

impl AssetOutputStep {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            content: None,
        }
    }

    /// Sets `content`.
    pub fn with_content(mut self, value: impl Into<Vec<crate::models::shared::Content>>) -> Self {
        self.content = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetTextBlock {
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl AssetTextBlock {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            text: None,
        }
    }

    /// Sets `text`.
    pub fn with_text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AssetImageBlock {
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

impl AssetImageBlock {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            data: None,
            mime_type: None,
            uri: None,
        }
    }

    /// Sets `data`.
    pub fn with_data(mut self, value: impl Into<String>) -> Self {
        self.data = Some(value.into());
        self
    }

    /// Sets `mime_type`.
    pub fn with_mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    /// Sets `uri`.
    pub fn with_uri(mut self, value: impl Into<String>) -> Self {
        self.uri = Some(value.into());
        self
    }
}

#[cfg(any(
    feature = "tag1",
    feature = "test-group-tag2",
    feature = "test-group-tag3"
))]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Detail {
    #[serde(flatten)]
    pub additional_properties: std::collections::HashMap<String, serde_json::Value>,
}

#[cfg(any(
    feature = "tag1",
    feature = "test-group-tag2",
    feature = "test-group-tag3"
))]
impl Detail {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            additional_properties: Default::default(),
        }
    }
}

#[cfg(any(
    feature = "tag1",
    feature = "test-group-tag2",
    feature = "test-group-tag3"
))]
/// Contains parameter or domain specific information related to the error and why it occurred.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DetailUnion {
    Str(String),
    Detail(crate::models::shared::Detail),
}

#[cfg(any(
    feature = "tag1",
    feature = "test-group-tag2",
    feature = "test-group-tag3"
))]
impl<'de> Deserialize<'de> for DetailUnion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, DetailUnion)> = None;
        if let Ok(v) = serde_json::from_value::<String>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, DetailUnion::Str(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<crate::models::shared::Detail>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, DetailUnion::Detail(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of DetailUnion",
            )),
        }
    }
}

#[cfg(any(
    feature = "tag1",
    feature = "test-group-tag2",
    feature = "test-group-tag3"
))]
/// Bad Request
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BadRequestResponse {
    /// HTTP status code
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_code: Option<f64>,
    /// Contains an explanation of the status_code as defined in HTTP/1.1 standard (RFC 7231)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The type of error returned
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_name: Option<String>,
    /// A human-readable message providing more details about the error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Contains parameter or domain specific information related to the error and why it occurred.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<crate::models::shared::DetailUnion>,
    /// Link to documentation of error type
    #[serde(rename = "ref", default, skip_serializing_if = "Option::is_none")]
    pub r#ref: Option<String>,
}

#[cfg(any(
    feature = "tag1",
    feature = "test-group-tag2",
    feature = "test-group-tag3"
))]
impl BadRequestResponse {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            status_code: None,
            error: None,
            type_name: None,
            message: None,
            detail: None,
            r#ref: None,
        }
    }

    /// Sets `status_code`.
    pub fn with_status_code(mut self, value: impl Into<f64>) -> Self {
        self.status_code = Some(value.into());
        self
    }

    /// Sets `error`.
    pub fn with_error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Sets `type_name`.
    pub fn with_type_name(mut self, value: impl Into<String>) -> Self {
        self.type_name = Some(value.into());
        self
    }

    /// Sets `message`.
    pub fn with_message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Sets `detail`.
    pub fn with_detail(mut self, value: impl Into<crate::models::shared::DetailUnion>) -> Self {
        self.detail = Some(value.into());
        self
    }

    /// Sets `r#ref`.
    pub fn with_ref(mut self, value: impl Into<String>) -> Self {
        self.r#ref = Some(value.into());
        self
    }
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Test2Response {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::utils::deserialize_some"
    )]
    pub test2: Option<Option<String>>,
    #[serde(rename = "someConst", default, skip_serializing_if = "Option::is_none")]
    pub some_const: Option<String>,
    /// A required but nullable field to verify error accessor type matching for nullable-only fields
    #[serde(rename = "requiredNullableField")]
    pub required_nullable_field: Option<String>,
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
impl Test2Response {
    /// Creates a value from its required fields.
    pub fn new(required_nullable_field: impl Into<Option<String>>) -> Self {
        Self {
            test2: None,
            some_const: None,
            required_nullable_field: required_nullable_field.into(),
        }
    }

    /// Sets `test2`.
    pub fn with_test2(mut self, value: impl Into<String>) -> Self {
        self.test2 = Some(Some(value.into()));
        self
    }

    /// Sends `test2` as an explicit null.
    pub fn with_null_test2(mut self) -> Self {
        self.test2 = Some(None);
        self
    }

    /// Sets `some_const`.
    pub fn with_some_const(mut self, value: impl Into<String>) -> Self {
        self.some_const = Some(value.into());
        self
    }
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Type {
    #[serde(rename = "type1")]
    SuperType1,
    #[serde(rename = "type2")]
    SuperType2,
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
impl Type {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            Type::SuperType1 => "type1",
            Type::SuperType2 => "type2",
        }
    }
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
impl AsRef<str> for Type {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
impl std::str::FromStr for Type {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "type1" => Ok(Type::SuperType1),
            "type2" => Ok(Type::SuperType2),
            other => Err(format!("unrecognized Type value {:?}", other)),
        }
    }
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Test2Request {
    /// A simple object that uses all our supported primitive types and enums and has optional properties.
    pub obj: crate::models::shared::ExhaustiveObject,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub r#type: Option<crate::models::shared::Type>,
}

#[cfg(any(feature = "test-group-tag2", feature = "test-group-tag3"))]
impl Test2Request {
    /// Creates a value from its required fields.
    pub fn new(obj: impl Into<crate::models::shared::ExhaustiveObject>) -> Self {
        Self {
            obj: obj.into(),
            r#type: None,
        }
    }

    /// Sets `r#type`.
    pub fn with_type(mut self, value: impl Into<crate::models::shared::Type>) -> Self {
        self.r#type = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-conflicts")]
/// A model that references both foo.Pet and bar.Pet to test import aliasing
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NamespaceConflictTest {
    /// A pet in the foo namespace
    #[serde(rename = "fooPet")]
    pub foo_pet: crate::models::shared::Pet,
    /// A pet in the bar namespace
    #[serde(rename = "barPet")]
    pub bar_pet: crate::models::shared::Pet,
}

#[cfg(feature = "namespace-tests-conflicts")]
impl NamespaceConflictTest {
    /// Creates a value from its required fields.
    pub fn new(
        foo_pet: impl Into<crate::models::shared::Pet>,
        bar_pet: impl Into<crate::models::shared::Pet>,
    ) -> Self {
        Self {
            foo_pet: foo_pet.into(),
            bar_pet: bar_pet.into(),
        }
    }
}

#[cfg(feature = "namespace-tests-conflicts")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ObjWithRenamedProperties {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct: Option<crate::models::shared::Boole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespaced: Option<crate::models::shared::Namespaced>,
    #[serde(rename = "shadow", default, skip_serializing_if = "Option::is_none")]
    pub overridden: Option<crate::models::shared::Boole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allof: Option<crate::models::shared::Aloof>,
}

#[cfg(feature = "namespace-tests-conflicts")]
impl ObjWithRenamedProperties {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            direct: None,
            namespaced: None,
            overridden: None,
            allof: None,
        }
    }

    /// Sets `direct`.
    pub fn with_direct(mut self, value: impl Into<crate::models::shared::Boole>) -> Self {
        self.direct = Some(value.into());
        self
    }

    /// Sets `namespaced`.
    pub fn with_namespaced(mut self, value: impl Into<crate::models::shared::Namespaced>) -> Self {
        self.namespaced = Some(value.into());
        self
    }

    /// Sets `overridden`.
    pub fn with_overridden(mut self, value: impl Into<crate::models::shared::Boole>) -> Self {
        self.overridden = Some(value.into());
        self
    }

    /// Sets `allof`.
    pub fn with_allof(mut self, value: impl Into<crate::models::shared::Aloof>) -> Self {
        self.allof = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-conflicts")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Aloof {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bool: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub int: Option<i64>,
}

#[cfg(feature = "namespace-tests-conflicts")]
impl Aloof {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            bool: None,
            int: None,
        }
    }

    /// Sets `bool`.
    pub fn with_bool(mut self, value: impl Into<bool>) -> Self {
        self.bool = Some(value.into());
        self
    }

    /// Sets `int`.
    pub fn with_int(mut self, value: impl Into<i64>) -> Self {
        self.int = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-conflicts")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Boole {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bool: Option<bool>,
}

#[cfg(feature = "namespace-tests-conflicts")]
impl Boole {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self { bool: None }
    }

    /// Sets `bool`.
    pub fn with_bool(mut self, value: impl Into<bool>) -> Self {
        self.bool = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-conflicts")]
/// A model that references Pet from foo, bar, and baz namespaces
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TripleNamespaceConflictTest {
    /// A pet in the foo namespace
    #[serde(rename = "fooPet")]
    pub foo_pet: crate::models::shared::Pet,
    /// A pet in the bar namespace
    #[serde(rename = "barPet")]
    pub bar_pet: crate::models::shared::Pet,
    /// A pet in the baz namespace with completely different schema
    #[serde(rename = "bazPet")]
    pub baz_pet: crate::models::shared::Pet,
}

#[cfg(feature = "namespace-tests-conflicts")]
impl TripleNamespaceConflictTest {
    /// Creates a value from its required fields.
    pub fn new(
        foo_pet: impl Into<crate::models::shared::Pet>,
        bar_pet: impl Into<crate::models::shared::Pet>,
        baz_pet: impl Into<crate::models::shared::Pet>,
    ) -> Self {
        Self {
            foo_pet: foo_pet.into(),
            bar_pet: bar_pet.into(),
            baz_pet: baz_pet.into(),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
/// A model that references enums and unions from different namespaces
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NamespaceTypesTest {
    /// Species of a pet in the foo namespace
    #[serde(rename = "fooSpecies")]
    pub foo_species: crate::models::shared::PetSpecies,
    /// Status of a pet in the bar namespace
    #[serde(rename = "barStatus")]
    pub bar_status: crate::models::shared::PetStatus,
    /// A discriminated union of animal types in the foo namespace
    #[serde(rename = "fooAnimal")]
    pub foo_animal: crate::models::shared::Animal,
    /// A non-discriminated union of vehicle types in the bar namespace
    #[serde(rename = "barVehicle")]
    pub bar_vehicle: crate::models::shared::Vehicle,
    /// An organization with nested inline schemas in the foo namespace
    #[serde(rename = "fooOrg")]
    pub foo_org: crate::models::shared::Organization,
}

#[cfg(feature = "namespace-tests-types")]
impl NamespaceTypesTest {
    /// Creates a value from its required fields.
    pub fn new(
        foo_species: impl Into<crate::models::shared::PetSpecies>,
        bar_status: impl Into<crate::models::shared::PetStatus>,
        foo_animal: impl Into<crate::models::shared::Animal>,
        bar_vehicle: impl Into<crate::models::shared::Vehicle>,
        foo_org: impl Into<crate::models::shared::Organization>,
    ) -> Self {
        Self {
            foo_species: foo_species.into(),
            bar_status: bar_status.into(),
            foo_animal: foo_animal.into(),
            bar_vehicle: bar_vehicle.into(),
            foo_org: foo_org.into(),
        }
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UserPassAuth {
    pub username: String,
    pub password: String,
}

impl UserPassAuth {
    /// Creates a value from its required fields.
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
        }
    }
}

impl std::fmt::Debug for UserPassAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UserPassAuth").finish_non_exhaustive()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SecurityOption2 {
    #[serde(rename = "bearerAuth")]
    pub bearer_auth: String,
    #[serde(rename = "MyApiKey")]
    pub my_api_key: String,
}

impl SecurityOption2 {
    /// Creates a value from its required fields.
    pub fn new(bearer_auth: impl Into<String>, my_api_key: impl Into<String>) -> Self {
        Self {
            bearer_auth: bearer_auth.into(),
            my_api_key: my_api_key.into(),
        }
    }
}

impl std::fmt::Debug for SecurityOption2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurityOption2").finish_non_exhaustive()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SecurityOption3 {
    pub oauth2: String,
}

impl SecurityOption3 {
    /// Creates a value from its required fields.
    pub fn new(oauth2: impl Into<String>) -> Self {
        Self {
            oauth2: oauth2.into(),
        }
    }
}

impl std::fmt::Debug for SecurityOption3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurityOption3").finish_non_exhaustive()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SecurityOption4 {
    pub username: String,
    pub password: String,
}

impl SecurityOption4 {
    /// Creates a value from its required fields.
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
        }
    }
}

impl std::fmt::Debug for SecurityOption4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurityOption4").finish_non_exhaustive()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SecurityOption5 {
    #[serde(rename = "mobileAuth")]
    pub mobile_auth: String,
}

impl SecurityOption5 {
    /// Creates a value from its required fields.
    pub fn new(mobile_auth: impl Into<String>) -> Self {
        Self {
            mobile_auth: mobile_auth.into(),
        }
    }
}

impl std::fmt::Debug for SecurityOption5 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurityOption5").finish_non_exhaustive()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SecurityOption6 {
    #[serde(rename = "clientCredentials")]
    pub client_credentials: String,
}

impl SecurityOption6 {
    /// Creates a value from its required fields.
    pub fn new(client_credentials: impl Into<String>) -> Self {
        Self {
            client_credentials: client_credentials.into(),
        }
    }
}

impl std::fmt::Debug for SecurityOption6 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecurityOption6").finish_non_exhaustive()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MyApiKey {
    #[serde(rename = "MyApiKey")]
    pub my_api_key: String,
}

impl MyApiKey {
    /// Creates a value from its required fields.
    pub fn new(my_api_key: impl Into<String>) -> Self {
        Self {
            my_api_key: my_api_key.into(),
        }
    }
}

impl std::fmt::Debug for MyApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MyApiKey").finish_non_exhaustive()
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Security {
    #[serde(
        rename = "UserPassAuth",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub user_pass_auth: Option<crate::models::shared::UserPassAuth>,
    #[serde(rename = "Option2", default, skip_serializing_if = "Option::is_none")]
    pub option2: Option<crate::models::shared::SecurityOption2>,
    #[serde(rename = "Option3", default, skip_serializing_if = "Option::is_none")]
    pub option3: Option<crate::models::shared::SecurityOption3>,
    #[serde(rename = "Option4", default, skip_serializing_if = "Option::is_none")]
    pub option4: Option<crate::models::shared::SecurityOption4>,
    #[serde(rename = "Option5", default, skip_serializing_if = "Option::is_none")]
    pub option5: Option<crate::models::shared::SecurityOption5>,
    #[serde(rename = "Option6", default, skip_serializing_if = "Option::is_none")]
    pub option6: Option<crate::models::shared::SecurityOption6>,
    #[serde(rename = "MyApiKey", default, skip_serializing_if = "Option::is_none")]
    pub my_api_key: Option<crate::models::shared::MyApiKey>,
}

impl Security {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            user_pass_auth: None,
            option2: None,
            option3: None,
            option4: None,
            option5: None,
            option6: None,
            my_api_key: None,
        }
    }

    /// Sets `user_pass_auth`.
    pub fn with_user_pass_auth(
        mut self,
        value: impl Into<crate::models::shared::UserPassAuth>,
    ) -> Self {
        self.user_pass_auth = Some(value.into());
        self
    }

    /// Sets `option2`.
    pub fn with_option2(
        mut self,
        value: impl Into<crate::models::shared::SecurityOption2>,
    ) -> Self {
        self.option2 = Some(value.into());
        self
    }

    /// Sets `option3`.
    pub fn with_option3(
        mut self,
        value: impl Into<crate::models::shared::SecurityOption3>,
    ) -> Self {
        self.option3 = Some(value.into());
        self
    }

    /// Sets `option4`.
    pub fn with_option4(
        mut self,
        value: impl Into<crate::models::shared::SecurityOption4>,
    ) -> Self {
        self.option4 = Some(value.into());
        self
    }

    /// Sets `option5`.
    pub fn with_option5(
        mut self,
        value: impl Into<crate::models::shared::SecurityOption5>,
    ) -> Self {
        self.option5 = Some(value.into());
        self
    }

    /// Sets `option6`.
    pub fn with_option6(
        mut self,
        value: impl Into<crate::models::shared::SecurityOption6>,
    ) -> Self {
        self.option6 = Some(value.into());
        self
    }

    /// Sets `my_api_key`.
    pub fn with_my_api_key(mut self, value: impl Into<crate::models::shared::MyApiKey>) -> Self {
        self.my_api_key = Some(value.into());
        self
    }
}

impl std::fmt::Debug for Security {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Security").finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DisriminatedUnionWithOneMember {
    ExhaustiveObject(crate::models::shared::ExhaustiveObject),
}

impl<'de> Deserialize<'de> for DisriminatedUnionWithOneMember {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let tag = value
            .get("type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        match tag.as_str() {
            "type1" => serde_json::from_value::<crate::models::shared::ExhaustiveObject>(value)
                .map(DisriminatedUnionWithOneMember::ExhaustiveObject)
                .map_err(serde::de::Error::custom),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized {} value {:?}",
                "type", other
            ))),
        }
    }
}

/// An image record
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImageRecord {
    /// Record type discriminator
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "imageId")]
    pub image_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
}

impl ImageRecord {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>, image_id: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            image_id: image_id.into(),
            caption: None,
        }
    }

    /// Sets `caption`.
    pub fn with_caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }
}

/// A text record
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TextRecord {
    /// Record type discriminator
    #[serde(rename = "type")]
    pub r#type: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl TextRecord {
    /// Creates a value from its required fields.
    pub fn new(r#type: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            text: text.into(),
            note: None,
        }
    }

    /// Sets `note`.
    pub fn with_note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }
}

/// A discriminated union with $-prefixed keys and x-speakeasy-discriminator overrides
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum VariantRecord {
    TextRecord(crate::models::shared::TextRecord),
    ImageRecord(crate::models::shared::ImageRecord),
}

impl<'de> Deserialize<'de> for VariantRecord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let tag = value
            .get("type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        match tag.as_str() {
            "\u{24}text" => serde_json::from_value::<crate::models::shared::TextRecord>(value)
                .map(VariantRecord::TextRecord)
                .map_err(serde::de::Error::custom),
            "\u{24}image" => serde_json::from_value::<crate::models::shared::ImageRecord>(value)
                .map(VariantRecord::ImageRecord)
                .map_err(serde::de::Error::custom),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized {} value {:?}",
                "type", other
            ))),
        }
    }
}

#[cfg(any(
    feature = "namespace-tests-conflicts",
    feature = "namespace-tests-single-bar",
    feature = "namespace-tests-single-foo"
))]
/// A pet in the bar namespace
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Pet {
    pub id: String,
    pub name: String,
    /// The owner of the pet
    pub owner: String,
}

#[cfg(any(
    feature = "namespace-tests-conflicts",
    feature = "namespace-tests-single-bar",
    feature = "namespace-tests-single-foo"
))]
impl Pet {
    /// Creates a value from its required fields.
    pub fn new(id: impl Into<String>, name: impl Into<String>, owner: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            owner: owner.into(),
        }
    }
}

#[cfg(feature = "namespace-tests-conflicts")]
/// A pet owner in the bar namespace
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PetOwner {
    #[serde(rename = "ownerId")]
    pub owner_id: i64,
    #[serde(rename = "fullName")]
    pub full_name: String,
    /// A pet in the bar namespace
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pet: Option<crate::models::shared::Pet>,
}

#[cfg(feature = "namespace-tests-conflicts")]
impl PetOwner {
    /// Creates a value from its required fields.
    pub fn new(owner_id: impl Into<i64>, full_name: impl Into<String>) -> Self {
        Self {
            owner_id: owner_id.into(),
            full_name: full_name.into(),
            pet: None,
        }
    }

    /// Sets `pet`.
    pub fn with_pet(mut self, value: impl Into<crate::models::shared::Pet>) -> Self {
        self.pet = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-types")]
/// A non-discriminated union of vehicle types in the bar namespace
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Vehicle {
    Car(crate::models::shared::Car),
    Bike(crate::models::shared::Bike),
}

#[cfg(feature = "namespace-tests-types")]
impl<'de> Deserialize<'de> for Vehicle {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut best: Option<(usize, Vehicle)> = None;
        if let Ok(v) = serde_json::from_value::<crate::models::shared::Car>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, Vehicle::Car(v)));
            }
        }
        if let Ok(v) = serde_json::from_value::<crate::models::shared::Bike>(value.clone()) {
            let score = crate::utils::union_score(&value, &v);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, Vehicle::Bike(v)));
            }
        }
        match best {
            Some((_, v)) => Ok(v),
            None => Err(serde::de::Error::custom(
                "data did not match any variant of Vehicle",
            )),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
/// A car in the bar namespace
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Car {
    pub wheels: i64,
    #[serde(rename = "engineType")]
    pub engine_type: String,
}

#[cfg(feature = "namespace-tests-types")]
impl Car {
    /// Creates a value from its required fields.
    pub fn new(wheels: impl Into<i64>, engine_type: impl Into<String>) -> Self {
        Self {
            wheels: wheels.into(),
            engine_type: engine_type.into(),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
/// A bike in the bar namespace
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Bike {
    pub wheels: i64,
    #[serde(rename = "hasPedals")]
    pub has_pedals: bool,
}

#[cfg(feature = "namespace-tests-types")]
impl Bike {
    /// Creates a value from its required fields.
    pub fn new(wheels: impl Into<i64>, has_pedals: impl Into<bool>) -> Self {
        Self {
            wheels: wheels.into(),
            has_pedals: has_pedals.into(),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
/// Status of a pet in the bar namespace
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PetStatus {
    #[serde(rename = "available")]
    Available,
    #[serde(rename = "adopted")]
    Adopted,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "unavailable")]
    Unavailable,
}

#[cfg(feature = "namespace-tests-types")]
impl PetStatus {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            PetStatus::Available => "available",
            PetStatus::Adopted => "adopted",
            PetStatus::Pending => "pending",
            PetStatus::Unavailable => "unavailable",
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
impl std::fmt::Display for PetStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(feature = "namespace-tests-types")]
impl AsRef<str> for PetStatus {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[cfg(feature = "namespace-tests-types")]
impl std::str::FromStr for PetStatus {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "available" => Ok(PetStatus::Available),
            "adopted" => Ok(PetStatus::Adopted),
            "pending" => Ok(PetStatus::Pending),
            "unavailable" => Ok(PetStatus::Unavailable),
            other => Err(format!("unrecognized PetStatus value {:?}", other)),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
/// Deeply nested inline object should also end up in foo namespace
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
}

#[cfg(feature = "namespace-tests-types")]
impl Location {
    /// Creates a value from its required fields.
    pub fn new(latitude: impl Into<f64>, longitude: impl Into<f64>) -> Self {
        Self {
            latitude: latitude.into(),
            longitude: longitude.into(),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
/// Inline address object should end up in foo namespace
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Address {
    pub street: String,
    pub city: String,
    /// Deeply nested inline object should also end up in foo namespace
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<crate::models::shared::Location>,
}

#[cfg(feature = "namespace-tests-types")]
impl Address {
    /// Creates a value from its required fields.
    pub fn new(street: impl Into<String>, city: impl Into<String>) -> Self {
        Self {
            street: street.into(),
            city: city.into(),
            location: None,
        }
    }

    /// Sets `location`.
    pub fn with_location(mut self, value: impl Into<crate::models::shared::Location>) -> Self {
        self.location = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-types")]
/// Inline department in array items should end up in foo namespace
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Department {
    #[serde(rename = "deptName")]
    pub dept_name: String,
    #[serde(rename = "headCount")]
    pub head_count: i64,
}

#[cfg(feature = "namespace-tests-types")]
impl Department {
    /// Creates a value from its required fields.
    pub fn new(dept_name: impl Into<String>, head_count: impl Into<i64>) -> Self {
        Self {
            dept_name: dept_name.into(),
            head_count: head_count.into(),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
/// An organization with nested inline schemas in the foo namespace
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Organization {
    pub name: String,
    /// Inline address object should end up in foo namespace
    pub address: crate::models::shared::Address,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub departments: Option<Vec<crate::models::shared::Department>>,
}

#[cfg(feature = "namespace-tests-types")]
impl Organization {
    /// Creates a value from its required fields.
    pub fn new(
        name: impl Into<String>,
        address: impl Into<crate::models::shared::Address>,
    ) -> Self {
        Self {
            name: name.into(),
            address: address.into(),
            departments: None,
        }
    }

    /// Sets `departments`.
    pub fn with_departments(
        mut self,
        value: impl Into<Vec<crate::models::shared::Department>>,
    ) -> Self {
        self.departments = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-types")]
/// A discriminated union of animal types in the foo namespace
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum Animal {
    Dog(crate::models::shared::Dog),
    Cat(crate::models::shared::Cat),
}

#[cfg(feature = "namespace-tests-types")]
impl<'de> Deserialize<'de> for Animal {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let tag = value
            .get("animalType")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        match tag.as_str() {
            "dog" => serde_json::from_value::<crate::models::shared::Dog>(value)
                .map(Animal::Dog)
                .map_err(serde::de::Error::custom),
            "cat" => serde_json::from_value::<crate::models::shared::Cat>(value)
                .map(Animal::Cat)
                .map_err(serde::de::Error::custom),
            other => Err(serde::de::Error::custom(format!(
                "unrecognized {} value {:?}",
                "animalType", other
            ))),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum DogAnimalType {
    #[serde(rename = "dog")]
    Dog,
}

#[cfg(feature = "namespace-tests-types")]
impl DogAnimalType {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            DogAnimalType::Dog => "dog",
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
impl std::fmt::Display for DogAnimalType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(feature = "namespace-tests-types")]
impl AsRef<str> for DogAnimalType {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[cfg(feature = "namespace-tests-types")]
impl std::str::FromStr for DogAnimalType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "dog" => Ok(DogAnimalType::Dog),
            other => Err(format!("unrecognized DogAnimalType value {:?}", other)),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
/// A dog in the foo namespace
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Dog {
    #[serde(rename = "animalType")]
    pub animal_type: crate::models::shared::DogAnimalType,
    pub breed: String,
    #[serde(
        rename = "barkVolume",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub bark_volume: Option<i64>,
}

#[cfg(feature = "namespace-tests-types")]
impl Dog {
    /// Creates a value from its required fields.
    pub fn new(
        animal_type: impl Into<crate::models::shared::DogAnimalType>,
        breed: impl Into<String>,
    ) -> Self {
        Self {
            animal_type: animal_type.into(),
            breed: breed.into(),
            bark_volume: None,
        }
    }

    /// Sets `bark_volume`.
    pub fn with_bark_volume(mut self, value: impl Into<i64>) -> Self {
        self.bark_volume = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-types")]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CatAnimalType {
    #[serde(rename = "cat")]
    Cat,
}

#[cfg(feature = "namespace-tests-types")]
impl CatAnimalType {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            CatAnimalType::Cat => "cat",
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
impl std::fmt::Display for CatAnimalType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(feature = "namespace-tests-types")]
impl AsRef<str> for CatAnimalType {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[cfg(feature = "namespace-tests-types")]
impl std::str::FromStr for CatAnimalType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "cat" => Ok(CatAnimalType::Cat),
            other => Err(format!("unrecognized CatAnimalType value {:?}", other)),
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
/// A cat in the foo namespace
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Cat {
    #[serde(rename = "animalType")]
    pub animal_type: crate::models::shared::CatAnimalType,
    #[serde(rename = "furLength")]
    pub fur_length: String,
    #[serde(
        rename = "meowFrequency",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub meow_frequency: Option<i64>,
}

#[cfg(feature = "namespace-tests-types")]
impl Cat {
    /// Creates a value from its required fields.
    pub fn new(
        animal_type: impl Into<crate::models::shared::CatAnimalType>,
        fur_length: impl Into<String>,
    ) -> Self {
        Self {
            animal_type: animal_type.into(),
            fur_length: fur_length.into(),
            meow_frequency: None,
        }
    }

    /// Sets `meow_frequency`.
    pub fn with_meow_frequency(mut self, value: impl Into<i64>) -> Self {
        self.meow_frequency = Some(value.into());
        self
    }
}

#[cfg(feature = "namespace-tests-types")]
/// Species of a pet in the foo namespace
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PetSpecies {
    #[serde(rename = "dog")]
    Dog,
    #[serde(rename = "cat")]
    Cat,
    #[serde(rename = "bird")]
    Bird,
    #[serde(rename = "fish")]
    Fish,
}

#[cfg(feature = "namespace-tests-types")]
impl PetSpecies {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            PetSpecies::Dog => "dog",
            PetSpecies::Cat => "cat",
            PetSpecies::Bird => "bird",
            PetSpecies::Fish => "fish",
        }
    }
}

#[cfg(feature = "namespace-tests-types")]
impl std::fmt::Display for PetSpecies {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(feature = "namespace-tests-types")]
impl AsRef<str> for PetSpecies {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[cfg(feature = "namespace-tests-types")]
impl std::str::FromStr for PetSpecies {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "dog" => Ok(PetSpecies::Dog),
            "cat" => Ok(PetSpecies::Cat),
            "bird" => Ok(PetSpecies::Bird),
            "fish" => Ok(PetSpecies::Fish),
            other => Err(format!("unrecognized PetSpecies value {:?}", other)),
        }
    }
}

#[cfg(feature = "namespace-tests-conflicts")]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Namespaced {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
}

#[cfg(feature = "namespace-tests-conflicts")]
impl Namespaced {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self { namespace: None }
    }

    /// Sets `namespace`.
    pub fn with_namespace(mut self, value: impl Into<String>) -> Self {
        self.namespace = Some(value.into());
        self
    }
}
