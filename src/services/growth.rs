//! Growth service for Appwrite SDK

use crate::client::Client;
use crate::input_file::InputFile;
use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Growth service allows you to contact the Appwrite team and record
/// self-hosted installations.
#[derive(Debug, Clone)]
pub struct Growth {
    client: Client,
}

impl Growth {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Create a conversation with the Appwrite team: support requests, product,
    /// docs and MCP feedback, enterprise, startup and partner applications, and
    /// event sponsorship requests. Signed in console users are identified by their
    /// session or JWT; everyone else must pass an email. MCP feedback needs a
    /// console user's OAuth access token. Attach a file of up to 5MB to support
    /// and feedback conversations.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_conversation(
        &self,
        r#type: crate::enums::ConversationType,
        email: Option<&str>,
        name: Option<&str>,
        subject: Option<&str>,
        message: Option<&str>,
        organization_id: Option<&str>,
        project_id: Option<&str>,
        attributes: Option<serde_json::Value>,
        attachment: Option<InputFile>,
    ) -> crate::error::Result<crate::models::GrowthConversation> {
        let mut params = HashMap::new();
        params.insert("type".to_string(), json!(r#type));
        if let Some(value) = email {
            params.insert("email".to_string(), json!(value));
        }
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        if let Some(value) = subject {
            params.insert("subject".to_string(), json!(value));
        }
        if let Some(value) = message {
            params.insert("message".to_string(), json!(value));
        }
        if let Some(value) = organization_id {
            params.insert("organizationId".to_string(), json!(value));
        }
        if let Some(value) = project_id {
            params.insert("projectId".to_string(), json!(value));
        }
        if let Some(value) = attributes {
            params.insert("attributes".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert(
            "content-type".to_string(),
            "multipart/form-data".to_string(),
        );
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/growth/conversations".to_string();

        if let Some(attachment) = attachment {
            self.client
                .upload(
                    Method::POST,
                    &path,
                    Some(api_headers),
                    params,
                    "attachment",
                    attachment,
                    None,
                )
                .await
        } else {
            self.client
                .call(Method::POST, &path, Some(api_headers), Some(params))
                .await
        }
    }

    /// Record a self-hosted installation. Every report is stored as its own row;
    /// the admin email is optional because headless CLI installs create no
    /// account.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_installation(
        &self,
        email: Option<&str>,
        name: Option<&str>,
        version: Option<&str>,
        domain: Option<&str>,
        database: Option<&str>,
        host_ip: Option<&str>,
        user_agent: Option<&str>,
        os: Option<&str>,
        arch: Option<&str>,
        cpus: Option<i64>,
        ram: Option<i64>,
    ) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        if let Some(value) = email {
            params.insert("email".to_string(), json!(value));
        }
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        if let Some(value) = version {
            params.insert("version".to_string(), json!(value));
        }
        if let Some(value) = domain {
            params.insert("domain".to_string(), json!(value));
        }
        if let Some(value) = database {
            params.insert("database".to_string(), json!(value));
        }
        if let Some(value) = host_ip {
            params.insert("hostIp".to_string(), json!(value));
        }
        if let Some(value) = user_agent {
            params.insert("userAgent".to_string(), json!(value));
        }
        if let Some(value) = os {
            params.insert("os".to_string(), json!(value));
        }
        if let Some(value) = arch {
            params.insert("arch".to_string(), json!(value));
        }
        if let Some(value) = cpus {
            params.insert("cpus".to_string(), json!(value));
        }
        if let Some(value) = ram {
            params.insert("ram".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/growth/installations".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Growth {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_growth_creation() {
        let client = Client::new();
        let service = Growth::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
