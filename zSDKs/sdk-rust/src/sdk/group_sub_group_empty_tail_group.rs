#![allow(clippy::doc_lazy_continuation)]

use super::*;

/// The `Group.SubGroup.empty.Tail` operations.
#[derive(Debug, Clone)]
pub struct GroupSubGroupEmptyTail {
    #[allow(dead_code)]
    pub(crate) config: Arc<SdkConfiguration>,
}

impl GroupSubGroupEmptyTail {
    #[allow(unused_variables, unused_mut, unused_assignments)]
    fn nested_group_op_request(&self, server_url: Option<&str>) -> PreparedRequest {
        let base_url = server_url.unwrap_or(self.config.server_url());
        let path = "/group/nested";
        let url = format!("{}{}", base_url.trim_end_matches('/'), path);
        #[allow(unused_mut)]
        let mut req = self.config.client.request(reqwest::Method::GET, url);
        const ERRORS: &[crate::errors::ErrorMapping] = &[];
        let op = OperationContext {
            id: "nestedGroupOp",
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

    /// An operation at the group's deepest level
    ///
    /// Notice that 'group.flattened' has no operations.
    pub fn nested_group_op(&self) -> Call<()> {
        let this = std::clone::Clone::clone(self);
        Call::new(
            self.config.clone(),
            Box::new(move |server_url: Option<&str>| this.nested_group_op_request(server_url)),
            |res, _| Box::pin(crate::utils::read_empty(res)),
            (),
        )
    }
}
