# openapi

SDK Review: A test document for reviewing the SDK.

> [!WARNING]
> Rust SDK generation is in alpha. The generated API may change between generator versions.

## Installation

```toml
[dependencies]
openapi = "0.0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Usage

```rust
use openapi::SDK;

#[tokio::main]
async fn main() -> Result<(), openapi::Error> {
    let sdk = SDK::builder().build()?;

    Ok(())
}
```

Operations are grouped by tag and reached through accessor methods on `SDK`. Every operation method returns a `Call`, and nothing is sent until its `send()` method is awaited, which returns `Result<T, openapi::Error>`.

## Per-call options

A `Call` has methods that change how that one call is made:

- `timeout(...)` to fail the call when it takes longer than the given duration, retries included.
- `retry_config(...)` and `disable_retries()` to change how the call is retried.
- `server_url(...)` to send the call to a different server.
- `header(...)` to set a request header.

## Configuration

`SDK::builder()` accepts:

- `server_url(...)` to override the server URL. Operations that declare their own server are not affected; use `server_url(...)` on their `Call` instead.
- `timeout(...)` to fail a call that takes longer than the given duration, retries included, for operations that do not set their own.
- `client(...)` to supply a configured `reqwest::Client`. The crate re-exports the `reqwest` version it is built against as `openapi::reqwest`.
- `security(...)` to set the credentials sent with every request.
- `security_source(...)` to supply the credentials from an asynchronous callback on every request, for example to refresh an expiring token.
- `hook(...)` to register a hook.
- `retry_config(...)` and `disable_retries()` to change how failed requests are retried.

Parameters the API declares as global also have a builder method. They are sent with every operation that accepts them, unless the operation's request sets its own value.

Values that are not set on the builder are read from these environment variables when the SDK is built:

- `SPEAKEASY_QUERY_PARAM1`
- `SPEAKEASY_DEPRECATED_QUERY_PARAM1`
- `SPEAKEASY_DEPRECATED_QUERY_PARAM2`
- `SPEAKEASY_LONE_QUERY_PARAM`

When more than one credential that is sent in the `Authorization` header is set, only the first one is sent.

## Cargo features

- `rustls` (default) uses rustls for TLS.
- `native-tls` uses the platform's TLS library instead. Turn the defaults off to drop rustls.
- Each group of operations is behind a feature of the same name, and all of them are enabled by default.

To compile only the groups you use, turn the defaults off and list them together with a TLS feature:

```toml
[dependencies]
openapi = { version = "0.0.1", default-features = false, features = ["rustls", "tag1"] }
```

Models used only by groups that are turned off are not compiled.

## Models

Models are built with `new`, which takes the required fields, followed by a `with_` method for each optional field:

```rust,ignore
let request = Request::new("required value").with_limit(50);
```

Fields are public, so a value can be read and changed in place. A field that is both optional and nullable also has a `with_null_` method, which sends an explicit null.

Models, enums and unions are `#[non_exhaustive]`, so a new field or value in the API is not a breaking change. A `match` on an enum needs a wildcard arm. Enums that the API may extend carry an `Unrecognized` variant, and unions an `Unknown` variant, holding the value as it was received. `as_str()` on a string enum and `value()` on an integer enum return the value sent to the API.

## Retries

Operations with a retry policy in the API description retry with exponential backoff, and honour a `Retry-After` response header. `retry_config(...)` replaces the policy for every operation and `disable_retries()` turns retries off.

## Pagination

The `Call` of a paginated operation also has a `pages()` method. It returns a `Result` holding a `Pager`, and each call to `next_page()` fetches one page until it returns `None`. Options set on the call apply to every page.

## Streaming

An operation that returns server-sent events or JSON lines returns an `EventStream`. Each call to `next()` waits for one item, and returns `None` when the stream ends. A timeout set on the SDK or the call covers the whole stream, so leave it unset or make it long enough for these operations.

## Request bodies

JSON, multipart, form-encoded, text and binary request bodies are supported. A file in a multipart body is a model holding a file name and the content as bytes.

For a required nullable JSON body, pass `None` to send JSON `null`. For a body that is both optional and nullable, `None` omits the body, `Some(None)` sends JSON `null`, and `Some(Some(value))` sends the value.

## Hooks

Implement `hooks::Hook` to change the SDK's settings while it is built (`sdk_init`), to change a request before each attempt to send it (`before_request`, which runs again on every retry), or to inspect or replace the outcome (`after_success`, `after_error`). The per-call methods are asynchronous, and every method has a default, so a hook implements only what it needs. Register hooks with `hook(...)` on the builder. To ship hooks with the SDK, register them in `src/hooks/registration.rs`. The generator creates this file once and preserves your edits.

## Errors

A request that could not be sent, or a response that could not be read, is returned as `Error::Transport`. Its `is_timeout()` and `is_connect()` methods tell a timeout from a failed connection.

Responses outside the 2xx range are returned as `Error::Api` with the status code, response headers and raw body. When the API documents an error model for the status code, the decoded body is available in `ApiError::data`.
