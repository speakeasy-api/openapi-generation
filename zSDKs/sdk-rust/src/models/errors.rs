#![allow(unused_imports)]
#![allow(
    clippy::doc_lazy_continuation,
    clippy::large_enum_variant,
    clippy::disallowed_names
)]

use serde::{Deserialize, Serialize};

/// A spec-defined error that collides with the built-in RequestTimeoutError in httpclienterrors.ts
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RequestTimeoutError {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl RequestTimeoutError {
    /// Creates a value from its required fields.
    pub fn new() -> Self {
        Self {
            code: None,
            message: None,
        }
    }

    /// Sets `code`.
    pub fn with_code(mut self, value: impl Into<i64>) -> Self {
        self.code = Some(value.into());
        self
    }

    /// Sets `message`.
    pub fn with_message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }
}
