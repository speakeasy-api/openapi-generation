#![allow(clippy::doc_lazy_continuation)]

use super::*;

/// The `namespaceTests.singleFoo` operations.
#[derive(Debug, Clone)]
pub struct NamespaceTestsSingleFoo {
    #[allow(dead_code)]
    pub(crate) config: Arc<SdkConfiguration>,
}

impl NamespaceTestsSingleFoo {
    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_single_namespace_foo_pet_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/singleNamespace/foo/pet";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getSingleNamespaceFooPet",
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

    /// Get Single Namespace Foo Pet
    ///
    /// This endpoint tests using a single component from the foo namespace.
    /// No import aliasing should be needed since there's no conflict within this group.
    pub fn get_single_namespace_foo_pet(&self) -> Call<crate::models::shared::Pet> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_single_namespace_foo_pet_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn create_single_namespace_foo_pet_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::shared::Pet,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/singleNamespace/foo/pet";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request;
            req = req.json(body);
        }
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "createSingleNamespaceFooPet",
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

    /// Create Single Namespace Foo Pet
    ///
    /// This endpoint tests creating a component in the foo namespace.
    /// No import aliasing should be needed since there's no conflict within this group.
    pub fn create_single_namespace_foo_pet(
        &self,
        request: crate::models::shared::Pet,
    ) -> Call<crate::models::shared::Pet> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.create_single_namespace_foo_pet_request(server_url, request)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }
}
