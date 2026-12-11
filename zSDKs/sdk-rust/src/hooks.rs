use crate::errors::{Error, TransportError};

/// Where hooks that ship with the SDK are registered.
pub mod registration;

/// The error a hook returns to stop an operation.
pub type HookError = Box<dyn std::error::Error + Send + Sync>;

/// The future a hook method returns.
pub type HookFuture<'a, T> =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, HookError>> + Send + 'a>>;

/// The settings a hook can change while the SDK is being built.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SdkInit {
    /// The server URL the SDK was configured with, if any.
    pub server_url: Option<String>,
    /// The HTTP client the SDK sends requests with.
    pub client: reqwest::Client,
    /// The version of this SDK.
    pub sdk_version: &'static str,
    /// The version of the generator that produced this SDK.
    pub gen_version: &'static str,
    /// The version of the API description this SDK was generated from.
    pub openapi_doc_version: &'static str,
}

/// Describes the operation a hook is running for.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct HookContext {
    /// The identifier of the operation being called.
    pub operation_id: &'static str,
    /// The server URL this call is sent to.
    pub server_url: String,
    /// The version of this SDK.
    pub sdk_version: &'static str,
    /// The version of the generator that produced this SDK.
    pub gen_version: &'static str,
    /// The version of the API description this SDK was generated from.
    pub openapi_doc_version: &'static str,
    /// The global parameters the SDK is configured with.
    pub globals: crate::Globals,
}

/// The outcome of a request that did not succeed.
#[derive(Debug)]
#[non_exhaustive]
pub enum Failure {
    /// The server answered with a status code of 400 or above.
    Response(reqwest::Response),
    /// The request could not be sent or the response could not be read.
    Transport(TransportError),
}

/// Customizes requests and responses for every operation.
///
/// Every method has a default that changes nothing, so a hook implements only
/// the ones it needs. The methods that run for each call return a boxed
/// future, so they can await:
///
/// ```ignore
/// fn before_request<'a>(
///     &'a self,
///     _ctx: &'a HookContext,
///     mut request: reqwest::Request,
/// ) -> HookFuture<'a, reqwest::Request> {
///     Box::pin(async move {
///         request.headers_mut().insert("x-example", "1".parse()?);
///         Ok(request)
///     })
/// }
/// ```
///
/// Returning an error stops the operation and surfaces it to the caller as
/// [`Error::Hook`].
pub trait Hook: Send + Sync {
    /// Called once while the SDK is being built.
    fn sdk_init(&self, init: SdkInit) -> SdkInit {
        init
    }

    /// Called with the fully built request before every attempt, so it runs
    /// again each time the request is retried.
    fn before_request<'a>(
        &'a self,
        _ctx: &'a HookContext,
        request: reqwest::Request,
    ) -> HookFuture<'a, reqwest::Request> {
        Box::pin(async move { Ok(request) })
    }

    /// Called with the final response when its status code is below 400.
    fn after_success<'a>(
        &'a self,
        _ctx: &'a HookContext,
        response: reqwest::Response,
    ) -> HookFuture<'a, reqwest::Response> {
        Box::pin(async move { Ok(response) })
    }

    /// Called after the last attempt when the request failed, either with a
    /// status code of 400 or above or without a response at all.
    fn after_error<'a>(
        &'a self,
        _ctx: &'a HookContext,
        failure: Failure,
    ) -> HookFuture<'a, Failure> {
        Box::pin(async move { Ok(failure) })
    }
}

/// The hooks registered with an SDK instance, run in registration order.
#[derive(Default)]
pub struct Hooks {
    hooks: Vec<Box<dyn Hook>>,
}

impl std::fmt::Debug for Hooks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hooks")
            .field("len", &self.hooks.len())
            .finish()
    }
}

impl Hooks {
    /// Adds a hook. Hooks run in the order they are registered.
    pub fn register(&mut self, hook: impl Hook + 'static) {
        self.hooks.push(Box::new(hook));
    }

    pub(crate) fn register_boxed(&mut self, hook: Box<dyn Hook>) {
        self.hooks.push(hook);
    }

    pub(crate) fn sdk_init(&self, mut init: SdkInit) -> SdkInit {
        for hook in &self.hooks {
            init = hook.sdk_init(init);
        }
        init
    }

    pub(crate) async fn before_request(
        &self,
        ctx: &HookContext,
        mut request: reqwest::Request,
    ) -> Result<reqwest::Request, Error> {
        for hook in &self.hooks {
            request = hook
                .before_request(ctx, request)
                .await
                .map_err(Error::Hook)?;
        }
        Ok(request)
    }

    pub(crate) async fn after_success(
        &self,
        ctx: &HookContext,
        mut response: reqwest::Response,
    ) -> Result<reqwest::Response, Error> {
        for hook in &self.hooks {
            response = hook
                .after_success(ctx, response)
                .await
                .map_err(Error::Hook)?;
        }
        Ok(response)
    }

    pub(crate) async fn after_error(
        &self,
        ctx: &HookContext,
        mut failure: Failure,
    ) -> Result<Failure, Error> {
        for hook in &self.hooks {
            failure = hook.after_error(ctx, failure).await.map_err(Error::Hook)?;
        }
        Ok(failure)
    }
}
