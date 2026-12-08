#![allow(clippy::doc_lazy_continuation)]

use super::*;

/// The `namespaceTests.conflicts` operations.
#[derive(Debug, Clone)]
pub struct NamespaceTestsConflicts {
    #[allow(dead_code)]
    pub(crate) config: Arc<SdkConfiguration>,
}

impl NamespaceTestsConflicts {
    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_namespace_conflict_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/namespaceConflict";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getNamespaceConflict",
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

    /// Get Namespace Conflict Test
    ///
    /// This endpoint tests the x-speakeasy-model-namespace extension by returning
    /// a model that references two different Pet types from different namespaces.
    /// The SDK should properly import and alias both Pet types.
    pub fn get_namespace_conflict(&self) -> Call<crate::models::shared::NamespaceConflictTest> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_namespace_conflict_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn put_namespace_conflict_request(
        &self,
        server_url: Option<&str>,
        request: Option<crate::models::shared::ObjWithRenamedProperties>,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/namespaceConflict";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::PUT, url);
        if let Some(body) = &request {
            req = req.json(body);
        }
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "putNamespaceConflict",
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

    /// Put Property Name Conflicts Behind
    ///
    /// This endpoint tests property name conflict resolution through
    /// x-speakeasy-name-override and x-speakeasy-model-namespace extensions.
    pub fn put_namespace_conflict(
        &self,
        request: Option<crate::models::shared::ObjWithRenamedProperties>,
    ) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.put_namespace_conflict_request(server_url, request)
            }),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn create_namespace_conflict_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::shared::Pet,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/namespaceConflict";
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
            id: "createNamespaceConflict",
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

    /// Create Namespace Conflict Test
    ///
    /// This endpoint tests creating with models from different namespaces.
    /// Uses foo.Pet in the request and bar.Pet in the response.
    pub fn create_namespace_conflict(
        &self,
        request: crate::models::shared::Pet,
    ) -> Call<crate::models::shared::Pet> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.create_namespace_conflict_request(server_url, request)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_triple_namespace_conflict_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/tripleNamespaceConflict";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getTripleNamespaceConflict",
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

    /// Get Triple Namespace Conflict Test
    ///
    /// This endpoint tests the x-speakeasy-model-namespace extension by returning
    /// a model that references three different Pet types from different namespaces.
    /// The SDK should properly import and alias all three Pet types.
    pub fn get_triple_namespace_conflict(
        &self,
    ) -> Call<crate::models::shared::TripleNamespaceConflictTest> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_triple_namespace_conflict_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_pet_owners_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/petOwners";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getPetOwners",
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

    /// Get Pet Owners
    ///
    /// This endpoint tests using PetOwner models from different namespaces.
    /// Returns both foo.PetOwner and bar.PetOwner in the response.
    pub fn get_pet_owners(&self) -> Call<crate::models::operations::GetPetOwnersResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.get_pet_owners_request(server_url)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }
}
