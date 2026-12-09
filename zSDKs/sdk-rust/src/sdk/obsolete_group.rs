#![allow(clippy::doc_lazy_continuation)]

use super::*;

/// A subSDK in which all operations are deprecated.
#[derive(Debug, Clone)]
pub struct Obsolete {
    #[allow(dead_code)]
    pub(crate) config: Arc<SdkConfiguration>,
}

impl Obsolete {
    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn deprecated1_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or("http://localhost:12345");
        let path = "/deprecated";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "deprecated1",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// Deprecated Operation
    pub fn deprecated1(&self) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.deprecated1_request(server_url)),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }
}
