#![allow(clippy::doc_lazy_continuation)]

use super::*;

/// The first tag.
#[derive(Debug, Clone)]
pub struct Tag1 {
    #[allow(dead_code)]
    pub(crate) config: Arc<SdkConfiguration>,
}

impl Tag1 {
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

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn auth_request(
        &self,
        server_url: Option<&str>,
        security: crate::models::operations::AuthSecurity,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/auth";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        {
            let security = &security;
            let mut authorized = false;
            {
                let value = &security.access_token;
                if !authorized {
                    req = req.bearer_auth(crate::utils::bearer_token(value));
                    authorized = true;
                }
            }
        }
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "auth",
            server_url: base_url.to_string(),
            retries: None,
            timeout: None,
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: true,
            security_fields: None,
        };
        Ok((op, req))
    }

    /// This operation aims at testing available OAuth2 scopes collection:
    ///  - only operation with oauth2 authorizationCode security flow
    ///  - belongs to a subSDK
    pub fn auth(&self, security: crate::models::operations::AuthSecurity) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.auth_request(server_url, security)),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn list_test1_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::ListTest1Request,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or("http://localhost:35123");
        let mut path = String::from("/test1/{page}");
        path = path.replace(
            "{page}",
            &crate::utils::path_value("page", &request.page, false)?,
        );
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        let mut query: Vec<(String, String)> = Vec::new();
        let global_0 = request
            .query_param1
            .clone()
            .or_else(|| self.config.globals.query_param1.clone());
        crate::utils::push_query(&mut query, "queryParam1", &global_0, true)?;
        crate::utils::push_query(&mut query, "queryParam2", &request.query_param2, true)?;
        req = req.query(&query);
        if let Some(value) = crate::utils::header_value(&request.header_param1, false)? {
            req = req.header("headerParam1", value);
        }
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[
            (&["400"], crate::errors::decode_bad_request_response),
            (&["500"], crate::errors::decode_error),
        ];
        let op = OperationContext {
            id: "listTest1",
            server_url: base_url.to_string(),
            retries: None,
            timeout: Some(std::time::Duration::from_millis(50000)),
            errors: ERRORS,
            uses_user_agent_header: false,
            skip_global_security: false,
            security_fields: Some(&["MyApiKey", "Option6"]),
        };
        Ok((op, req))
    }

    /// Get Test1
    ///
    /// This is a {{test}} endpoint.
    /// It has a description.
    pub fn list_test1(
        &self,
        request: crate::models::operations::ListTest1Request,
    ) -> Call<crate::models::operations::ListTest1ResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.list_test1_request(server_url, request)),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }

    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn post_file_with_encoding_request(
        &self,
        server_url: Option<&str>,
        request: crate::models::operations::PostFileWithEncodingRequest,
    ) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/fileWithEncoding";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::POST, url);
        {
            let body = &request;
            let mut form = crate::utils::Multipart::new();
            for file in std::iter::once(&body.file) {
                form.file("file", &file.file_name, &file.content);
            }
            for file in body.attachment.iter() {
                form.file("attachment", &file.file_name, &file.content);
            }
            form.field("fileName", &body.file_name, false)?;
            form.field("filePurpose", &body.file_purpose, false)?;
            form.field("metadata", &body.metadata, true)?;
            req = req
                .header("Content-Type", form.content_type())
                .body(form.finish());
        }
        req = req.header("Accept", "application/json");
        const ERRORS: &[crate::errors::ErrorMapping] = &[(&["415"], crate::errors::decode_error)];
        let op = OperationContext {
            id: "postFileWithEncoding",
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

    /// Post File With Encoding
    ///
    /// This endpoint tests the encoding field with multipart/form-data content type.
    /// According to OpenAPI 3.0.3 spec, the encoding field is valid for both
    /// application/x-www-form-urlencoded and multipart/* media types.
    ///
    /// This test includes multiple content types for the file field to verify
    /// handling of comma-separated content types in encoding.
    pub fn post_file_with_encoding(
        &self,
        request: crate::models::operations::PostFileWithEncodingRequest,
    ) -> Call<crate::models::operations::PostFileWithEncodingResponseBody> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| {
                this.post_file_with_encoding_request(server_url, request)
            }),
            |res, page| Box::pin(crate::utils::read_json(res, page)),
            (),
        )
    }
}
