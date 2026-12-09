#![allow(unused_imports)]
#![allow(
    clippy::doc_lazy_continuation,
    clippy::large_enum_variant,
    clippy::disallowed_names
)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PaymentCreatedType {
    #[serde(rename = "payment.created")]
    PaymentCreated,
}

impl PaymentCreatedType {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            PaymentCreatedType::PaymentCreated => "payment.created",
        }
    }
}

impl std::fmt::Display for PaymentCreatedType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for PaymentCreatedType {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for PaymentCreatedType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "payment.created" => Ok(PaymentCreatedType::PaymentCreated),
            other => Err(format!("unrecognized PaymentCreatedType value {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentCreatedRequest {
    /// Payment amount
    pub amount: String,
    #[serde(rename = "type")]
    pub r#type: crate::models::webhooks::PaymentCreatedType,
}

impl PaymentCreatedRequest {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(
        amount: impl Into<String>,
        r#type: crate::models::webhooks::PaymentCreatedType,
    ) -> Self {
        Self::new_inner(amount.into(), r#type)
    }

    fn new_inner(amount: String, r#type: crate::models::webhooks::PaymentCreatedType) -> Self {
        Self { amount, r#type }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PaymentUpdatedType {
    #[serde(rename = "payment.updated")]
    PaymentUpdated,
}

impl PaymentUpdatedType {
    /// The value sent to and received from the API.
    pub fn as_str(&self) -> &str {
        match self {
            PaymentUpdatedType::PaymentUpdated => "payment.updated",
        }
    }
}

impl std::fmt::Display for PaymentUpdatedType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for PaymentUpdatedType {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl std::str::FromStr for PaymentUpdatedType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "payment.updated" => Ok(PaymentUpdatedType::PaymentUpdated),
            other => Err(format!("unrecognized PaymentUpdatedType value {:?}", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PaymentUpdatedRequest {
    /// Payment amount
    pub amount: String,
    #[serde(rename = "type")]
    pub r#type: crate::models::webhooks::PaymentUpdatedType,
}

impl PaymentUpdatedRequest {
    /// Creates a value from its required fields.
    #[inline]
    pub fn new(
        amount: impl Into<String>,
        r#type: crate::models::webhooks::PaymentUpdatedType,
    ) -> Self {
        Self::new_inner(amount.into(), r#type)
    }

    fn new_inner(amount: String, r#type: crate::models::webhooks::PaymentUpdatedType) -> Self {
        Self { amount, r#type }
    }
}
