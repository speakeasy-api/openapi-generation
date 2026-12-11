//! SDK Review: A test document for reviewing the SDK.
//!
//! This document will show case as many of our features as possible in as little operations/models as possible.
//! This will then generate a SDK that we can more easily review than the test SDKs based on uber.yaml spec.
/// The error type operations return and the typed error bodies of the API.
pub mod errors;
/// Hooks that observe or change requests and responses.
pub mod hooks;
/// The request and response models of the API.
pub mod models;
/// Retry configuration.
pub mod retries;
mod sdk;
/// Responses that are read as a stream of items.
pub mod stream;
/// Domain types and nullable fields used in generated models.
pub mod types;
mod utils;

pub use errors::{ApiError, Error, ErrorData, TransportError};
pub use reqwest;
pub use sdk::*;
pub use types::Nullable;
