#![allow(clippy::doc_lazy_continuation)]

use super::*;

/// The `namespaceTests.types` operations.
#[derive(Debug, Clone)]
pub struct NamespaceTestsTypes {
    #[allow(dead_code)]
    pub(crate) config: Arc<SdkConfiguration>,
}

impl NamespaceTestsTypes {
    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_namespace_types_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/namespaceTypes";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getNamespaceTypes",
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

    /// Get Namespace Types Test
    ///
    /// This endpoint tests x-speakeasy-model-namespace with enums, discriminated unions,
    /// non-discriminated unions, and models with nested inline schemas.
    pub fn get_namespace_types(&self) -> Call<crate::models::shared::NamespaceTypesTest> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.get_namespace_types_request(server_url)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_namespace_animal_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/namespaceAnimal";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getNamespaceAnimal",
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

    /// Get Namespace Animal (Discriminated Union)
    ///
    /// This endpoint tests a discriminated union type in a custom namespace.
    /// The response can be either a foo.Dog or foo.Cat.
    pub fn get_namespace_animal(&self) -> Call<crate::models::shared::Animal> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.get_namespace_animal_request(server_url)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_namespace_vehicle_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/namespaceVehicle";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getNamespaceVehicle",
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

    /// Get Namespace Vehicle (Non-Discriminated Union)
    ///
    /// This endpoint tests a non-discriminated union type in a custom namespace.
    /// The response can be either a bar.Car or bar.Bike.
    pub fn get_namespace_vehicle(&self) -> Call<crate::models::shared::Vehicle> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_namespace_vehicle_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn get_namespace_organization_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/namespaceOrganization";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "getNamespaceOrganization",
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

    /// Get Namespace Organization (Nested Inline Schemas)
    ///
    /// This endpoint tests nested inline object schemas in a custom namespace.
    /// The organization model contains nested address and department types that
    /// should inherit the foo namespace.
    pub fn get_namespace_organization(&self) -> Call<crate::models::shared::Organization> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.get_namespace_organization_request(server_url)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }
}
