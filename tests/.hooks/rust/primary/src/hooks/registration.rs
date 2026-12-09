use super::{Failure, Hook, HookContext, HookFuture, Hooks, SdkInit};
use reqwest::header::{HeaderValue, AUTHORIZATION, USER_AGENT};
use std::sync::OnceLock;

#[derive(Default)]
struct TestHook {
    init_sdk_version: OnceLock<&'static str>,
}

impl Hook for TestHook {
    fn sdk_init(&self, init: SdkInit) -> SdkInit {
        let _ = self.init_sdk_version.set(init.sdk_version);
        init
    }

    fn before_request<'a>(
        &'a self,
        ctx: &'a HookContext,
        mut request: reqwest::Request,
    ) -> HookFuture<'a, reqwest::Request> {
        Box::pin(async move {
            request
                .headers_mut()
                .insert("idempotency-key", HeaderValue::from_static("some-key"));

            match ctx.operation_id {
                "testHooks" => {
                    let kept: Vec<(String, String)> = request
                        .url()
                        .query_pairs()
                        .filter(|(name, _)| name != "someParam")
                        .map(|(name, value)| (name.into_owned(), value.into_owned()))
                        .collect();
                    request
                        .url_mut()
                        .query_pairs_mut()
                        .clear()
                        .extend_pairs(kept)
                        .append_pair("someParam", "overriddenParam");
                }
                "authorizationHeaderModification" => {
                    let current = request
                        .headers()
                        .get(AUTHORIZATION)
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or_default()
                        .to_string();
                    request
                        .headers_mut()
                        .insert(AUTHORIZATION, format!("{current} modified").parse()?);
                }
                "hooksCustomUserAgent" => {
                    let headers = request.headers_mut();
                    headers.insert(
                        USER_AGENT,
                        format!("acme-corp/{} acme-corp/rust", ctx.sdk_version).parse()?,
                    );
                    headers.insert("x-test-gen-version", ctx.gen_version.parse()?);
                    headers.insert("x-test-doc-version", ctx.openapi_doc_version.parse()?);
                    headers.insert(
                        "x-test-init-sdk-version",
                        self.init_sdk_version.get().copied().unwrap_or_default().parse()?,
                    );
                }
                _ => {}
            }

            Ok(request)
        })
    }

    fn after_success<'a>(
        &'a self,
        ctx: &'a HookContext,
        response: reqwest::Response,
    ) -> HookFuture<'a, reqwest::Response> {
        Box::pin(async move {
            if ctx.operation_id == "testHooksAfterResponse" {
                return Err("validation failed".into());
            }
            Ok(response)
        })
    }

    fn after_error<'a>(&'a self, ctx: &'a HookContext, failure: Failure) -> HookFuture<'a, Failure> {
        Box::pin(async move {
            if ctx.operation_id == "testHooksError" {
                return match &failure {
                    Failure::Response(response) if response.status().as_u16() != 400 => {
                        Err("expected status code 400".into())
                    }
                    _ => Err("special test error case".into()),
                };
            }
            Ok(failure)
        })
    }
}

pub fn init_hooks(hooks: &mut Hooks) {
    hooks.register(TestHook::default());
}
