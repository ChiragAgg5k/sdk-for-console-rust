//! Installation model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Installation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Installation {
    /// Function ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Function creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Function update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// VCS (Version Control System) provider name.
    #[serde(rename = "provider")]
    pub provider: String,
    /// VCS (Version Control System) organization name.
    #[serde(rename = "organization")]
    pub organization: String,
    /// VCS (Version Control System) installation ID.
    #[serde(rename = "providerInstallationId")]
    #[serde(default = "default_provider_installation_id")]
    pub provider_installation_id: String,
    /// VCS (Version Control System) organization URL. Points at the configured
    /// instance, which is not the provider's own host for a self-hosted install.
    #[serde(rename = "organizationUrl")]
    #[serde(default = "default_organization_url")]
    pub organization_url: String,
    /// Whether the installation belongs to a personal account rather than an
    /// organization.
    #[serde(rename = "personal")]
    #[serde(default = "default_personal")]
    pub personal: bool,
    /// Whether code review is turned on for repositories added to the installation
    /// later.
    #[serde(rename = "reviewNewRepositories")]
    #[serde(default = "default_review_new_repositories")]
    pub review_new_repositories: bool,
}

fn default_id() -> String {
    "".to_string()
}

fn default_created_at() -> String {
    "".to_string()
}

fn default_updated_at() -> String {
    "".to_string()
}

fn default_provider_installation_id() -> String {
    "".to_string()
}

fn default_organization_url() -> String {
    "".to_string()
}

fn default_personal() -> bool {
    false
}

fn default_review_new_repositories() -> bool {
    false
}

impl Installation {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get created_at
    pub fn created_at(&self) -> &String {
        &self.created_at
    }

    /// Get updated_at
    pub fn updated_at(&self) -> &String {
        &self.updated_at
    }

    /// Get provider
    pub fn provider(&self) -> &String {
        &self.provider
    }

    /// Get organization
    pub fn organization(&self) -> &String {
        &self.organization
    }

    /// Get provider_installation_id
    pub fn provider_installation_id(&self) -> &String {
        &self.provider_installation_id
    }

    /// Get organization_url
    pub fn organization_url(&self) -> &String {
        &self.organization_url
    }

    /// Get personal
    pub fn personal(&self) -> &bool {
        &self.personal
    }

    /// Get review_new_repositories
    pub fn review_new_repositories(&self) -> &bool {
        &self.review_new_repositories
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_installation_creation() {
        let _model = <Installation as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.provider();
        let _ = _model.organization();
        let _ = _model.provider_installation_id();
        let _ = _model.organization_url();
        let _ = _model.personal();
        let _ = _model.review_new_repositories();
    }

    #[test]
    fn test_installation_serialization() {
        let model = <Installation as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Installation, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
