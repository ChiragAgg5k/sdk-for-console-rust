//! ProviderRepositoryRuntime model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// ProviderRepositoryRuntime
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ProviderRepositoryRuntime {
    /// VCS (Version Control System) repository ID.
    #[serde(rename = "id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// VCS (Version Control System) repository name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// VCS (Version Control System) organization name
    #[serde(rename = "organization")]
    pub organization: String,
    /// VCS (Version Control System) provider name.
    #[serde(rename = "provider")]
    #[serde(default = "default_provider")]
    pub provider: String,
    /// Is VCS (Version Control System) repository private?
    #[serde(rename = "private")]
    #[serde(default = "default_private")]
    pub private: bool,
    /// VCS (Version Control System) repository's default branch name.
    #[serde(rename = "defaultBranch")]
    #[serde(default = "default_default_branch")]
    pub default_branch: String,
    /// VCS (Version Control System) installation ID.
    #[serde(rename = "providerInstallationId")]
    #[serde(default = "default_provider_installation_id")]
    pub provider_installation_id: String,
    /// Is VCS (Version Control System) repository authorized for the installation?
    #[serde(rename = "authorized")]
    #[serde(default = "default_authorized")]
    pub authorized: bool,
    /// Last commit date in ISO 8601 format.
    #[serde(rename = "pushedAt")]
    pub pushed_at: String,
    /// Environment variables found in .env files
    #[serde(rename = "variables")]
    #[serde(default = "default_variables")]
    pub variables: Vec<String>,
    /// Auto-detected runtime. Empty if type is not "runtime".
    #[serde(rename = "runtime")]
    #[serde(default = "default_runtime")]
    pub runtime: String,
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_provider() -> String {
    "".to_string()
}

fn default_private() -> bool {
    false
}

fn default_default_branch() -> String {
    "".to_string()
}

fn default_provider_installation_id() -> String {
    "".to_string()
}

fn default_authorized() -> bool {
    false
}

fn default_variables() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_runtime() -> String {
    "".to_string()
}

impl ProviderRepositoryRuntime {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get organization
    pub fn organization(&self) -> &String {
        &self.organization
    }

    /// Get provider
    pub fn provider(&self) -> &String {
        &self.provider
    }

    /// Get private
    pub fn private(&self) -> &bool {
        &self.private
    }

    /// Get default_branch
    pub fn default_branch(&self) -> &String {
        &self.default_branch
    }

    /// Get provider_installation_id
    pub fn provider_installation_id(&self) -> &String {
        &self.provider_installation_id
    }

    /// Get authorized
    pub fn authorized(&self) -> &bool {
        &self.authorized
    }

    /// Get pushed_at
    pub fn pushed_at(&self) -> &String {
        &self.pushed_at
    }

    /// Get variables
    pub fn variables(&self) -> &Vec<String> {
        &self.variables
    }

    /// Get runtime
    pub fn runtime(&self) -> &String {
        &self.runtime
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_repository_runtime_creation() {
        let _model = <ProviderRepositoryRuntime as Default>::default();
        let _ = _model.id();
        let _ = _model.name();
        let _ = _model.organization();
        let _ = _model.provider();
        let _ = _model.private();
        let _ = _model.default_branch();
        let _ = _model.provider_installation_id();
        let _ = _model.authorized();
        let _ = _model.pushed_at();
        let _ = _model.variables();
        let _ = _model.runtime();
    }

    #[test]
    fn test_provider_repository_runtime_serialization() {
        let model = <ProviderRepositoryRuntime as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ProviderRepositoryRuntime, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
