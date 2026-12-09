#![allow(clippy::doc_lazy_continuation)]

use super::*;

/// The `testGroup.tag3` operations.
#[derive(Debug, Clone)]
pub struct TestGroupTag3 {
    #[allow(dead_code)]
    pub(crate) config: Arc<SdkConfiguration>,
}

impl TestGroupTag3 {
    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn post_test_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::PostTest2Request,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or("http://localhost:35123");
        let path = "/test2";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        let mut query: Vec<(String, String)> = Vec::new();
        let global_0 = request
            .deprecated_query_param1
            .clone()
            .or_else(|| self.config.globals.deprecated_query_param1.clone());
        crate::utils::push_query(&mut query, "deprecatedQueryParam1", &global_0, true)?;
        let global_1 = request
            .deprecated_query_param2
            .clone()
            .or_else(|| self.config.globals.deprecated_query_param2.clone());
        crate::utils::push_query(&mut query, "deprecatedQueryParam2", &global_1, true)?;
        req = req.query(&query);
        {
            let body = &request.test2_request;
            req = req.json(body);
        }
        req = req.header("Accept", "multipart/form-data");
        const ERRORS: &[crate::errors::ErrorMapping] = &[
            (&["400"], crate::errors::decode_bad_request_response),
            (&["404"], crate::errors::decode_error),
            (&["500"], crate::errors::decode_test2_response),
        ];
        let op = OperationContext {
            id: "postTest2",
            server_url: base_url.to_string(),
            retries: Some(crate::retries::RetryConfig::backoff(
                10,
                200,
                1.5,
                1000,
                &["404"],
                true,
            )),
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: Some(&["MyApiKey"]),
        };
        Ok((op, req))
    }

    /// Post Test2
    ///
    /// This is a test endpoint.
    /// It has a description.
    pub fn post_test(
        &self,
        request: crate::models::operations::PostTest2Request,
    ) -> Call<Option<crate::types::Binary>> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.post_test_request(server_url, request)),
            |res, _| {
                Box::pin(async move {
                    match res.status().as_u16() {
                        200 => crate::utils::read_bytes(res).await.map(Some),
                        _ => Ok(None),
                    }
                })
            },
            (),
        )
    }
}
