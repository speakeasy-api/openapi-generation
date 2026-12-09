use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{fmt, str::FromStr};

/// An optional, nullable JSON field or request body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Nullable<T> {
    /// Omit the field or body.
    #[default]
    Undefined,
    /// Send or receive JSON null.
    Null,
    /// Send or receive a value.
    Value(T),
}

impl<T> Nullable<T> {
    /// Returns whether the field or body is absent.
    pub fn is_undefined(&self) -> bool {
        matches!(self, Self::Undefined)
    }

    /// Borrows the value, if one is present.
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Value(value) => Some(value),
            _ => None,
        }
    }
}

impl<T: Serialize> Serialize for Nullable<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Value(value) => value.serialize(serializer),
            Self::Undefined | Self::Null => serializer.serialize_none(),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Nullable<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Option::deserialize(deserializer)? {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}

macro_rules! wire_string {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// Returns the original wire text.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value)
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.into())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

wire_string!(Date, "An OpenAPI full-date string.");
wire_string!(
    DateTime,
    "An RFC 3339 date-time string, preserving the original offset and precision."
);
wire_string!(
    DecimalString,
    "A decimal encoded as a JSON string, preserving its original spelling."
);
wire_string!(Base64Bytes, "Bytes encoded as a base64 JSON string.");

/// A decimal encoded as a JSON number, preserving precision on the wire.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Decimal(serde_json::Number);

impl FromStr for Decimal {
    type Err = serde_json::Error;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl From<serde_json::Number> for Decimal {
    fn from(value: serde_json::Number) -> Self {
        Self(value)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

#[cfg(feature = "bytes")]
type BinaryStorage = bytes::Bytes;
#[cfg(not(feature = "bytes"))]
type BinaryStorage = Vec<u8>;

/// The uninterpreted bytes of a binary request, file, or response.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Binary(BinaryStorage);

impl AsRef<[u8]> for Binary {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl std::ops::Deref for Binary {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        self.as_ref()
    }
}

impl From<Vec<u8>> for Binary {
    fn from(value: Vec<u8>) -> Self {
        #[cfg(feature = "bytes")]
        let value = bytes::Bytes::from(value);
        Self(value)
    }
}

impl From<Binary> for Vec<u8> {
    fn from(value: Binary) -> Self {
        let bytes = value.0;
        #[cfg(feature = "bytes")]
        let bytes = Vec::from(bytes);
        bytes
    }
}

impl From<&[u8]> for Binary {
    fn from(value: &[u8]) -> Self {
        Self::from(value.to_vec())
    }
}

impl From<Binary> for reqwest::Body {
    fn from(value: Binary) -> Self {
        Self::from(value.0)
    }
}

#[cfg(feature = "bytes")]
impl From<bytes::Bytes> for Binary {
    fn from(value: bytes::Bytes) -> Self {
        Self(value)
    }
}

#[cfg(feature = "bytes")]
impl From<Binary> for bytes::Bytes {
    fn from(value: Binary) -> Self {
        value.0
    }
}

#[cfg(feature = "bytes")]
impl From<bytes::Bytes> for Base64Bytes {
    fn from(value: bytes::Bytes) -> Self {
        use base64::{Engine, engine::general_purpose::STANDARD};
        Self(STANDARD.encode(value))
    }
}

#[cfg(feature = "bytes")]
impl TryFrom<&Base64Bytes> for bytes::Bytes {
    type Error = base64::DecodeError;
    fn try_from(value: &Base64Bytes) -> Result<Self, Self::Error> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        STANDARD.decode(value.as_str()).map(Self::from)
    }
}

#[cfg(feature = "chrono")]
mod chrono_types {
    use super::{Date, DateTime};
    use chrono::{FixedOffset, NaiveDate, TimeZone};

    impl From<NaiveDate> for Date {
        fn from(value: NaiveDate) -> Self {
            Self(value.to_string())
        }
    }
    impl TryFrom<&Date> for NaiveDate {
        type Error = chrono::ParseError;
        fn try_from(value: &Date) -> Result<Self, Self::Error> {
            value.as_str().parse()
        }
    }
    impl<Tz: TimeZone> From<chrono::DateTime<Tz>> for DateTime {
        fn from(value: chrono::DateTime<Tz>) -> Self {
            Self(value.to_rfc3339())
        }
    }
    impl TryFrom<&DateTime> for chrono::DateTime<FixedOffset> {
        type Error = chrono::ParseError;
        fn try_from(value: &DateTime) -> Result<Self, Self::Error> {
            Self::parse_from_rfc3339(value.as_str())
        }
    }
}

#[cfg(feature = "jiff")]
mod jiff_types {
    use super::{Date, DateTime};

    impl From<jiff::civil::Date> for Date {
        fn from(value: jiff::civil::Date) -> Self {
            Self(value.to_string())
        }
    }
    impl TryFrom<&Date> for jiff::civil::Date {
        type Error = jiff::Error;
        fn try_from(value: &Date) -> Result<Self, Self::Error> {
            value.as_str().parse()
        }
    }
    impl From<jiff::Timestamp> for DateTime {
        fn from(value: jiff::Timestamp) -> Self {
            Self(value.to_string())
        }
    }
    impl TryFrom<&DateTime> for jiff::Timestamp {
        type Error = jiff::Error;
        fn try_from(value: &DateTime) -> Result<Self, Self::Error> {
            value.as_str().parse()
        }
    }
}

#[cfg(feature = "time")]
mod time_types {
    use super::{Date, DateTime};
    use time::{
        OffsetDateTime, format_description::well_known::Rfc3339, macros::format_description,
    };

    impl From<time::Date> for Date {
        fn from(value: time::Date) -> Self {
            Self(value.to_string())
        }
    }
    impl TryFrom<&Date> for time::Date {
        type Error = time::error::Parse;
        fn try_from(value: &Date) -> Result<Self, Self::Error> {
            Self::parse(value.as_str(), format_description!("[year]-[month]-[day]"))
        }
    }
    impl TryFrom<OffsetDateTime> for DateTime {
        type Error = time::error::Format;
        fn try_from(value: OffsetDateTime) -> Result<Self, Self::Error> {
            value.format(&Rfc3339).map(Self)
        }
    }
    impl TryFrom<&DateTime> for OffsetDateTime {
        type Error = time::error::Parse;
        fn try_from(value: &DateTime) -> Result<Self, Self::Error> {
            Self::parse(value.as_str(), &Rfc3339)
        }
    }
}

#[cfg(feature = "rust_decimal")]
mod decimal_types {
    use super::{Decimal, DecimalString};
    use rust_decimal::Decimal as Native;

    fn parse(text: &str) -> Result<Native, rust_decimal::Error> {
        if let Some((mantissa, _)) = text.split_once(['e', 'E']) {
            Native::from_str_exact(mantissa)?;
            Native::from_scientific(text)
        } else {
            Native::from_str_exact(text)
        }
    }

    impl From<Native> for DecimalString {
        fn from(value: Native) -> Self {
            Self(value.to_string())
        }
    }
    impl TryFrom<&DecimalString> for Native {
        type Error = rust_decimal::Error;
        fn try_from(value: &DecimalString) -> Result<Self, Self::Error> {
            parse(value.as_str())
        }
    }
    impl From<Native> for Decimal {
        fn from(value: Native) -> Self {
            value
                .to_string()
                .parse()
                .expect("decimal Display produces a JSON number")
        }
    }
    impl TryFrom<&Decimal> for Native {
        type Error = rust_decimal::Error;
        fn try_from(value: &Decimal) -> Result<Self, Self::Error> {
            parse(&value.to_string())
        }
    }
}
