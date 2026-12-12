//! ProviderRepositoryRuntimeList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Runtime Provider Repositories List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ProviderRepositoryRuntimeList {
    /// Total number of runtimeProviderRepositories that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of runtimeProviderRepositories.
    #[serde(rename = "runtimeProviderRepositories")]
    #[serde(default = "default_runtime_provider_repositories")]
    pub runtime_provider_repositories: Vec<crate::models::ProviderRepositoryRuntime>,
    /// Provider repository list type.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
}

fn default_total() -> i64 {
    0
}

fn default_runtime_provider_repositories() -> Vec<crate::models::ProviderRepositoryRuntime> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_type() -> String {
    "runtime".to_string()
}

impl ProviderRepositoryRuntimeList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get runtime_provider_repositories
    pub fn runtime_provider_repositories(&self) -> &Vec<crate::models::ProviderRepositoryRuntime> {
        &self.runtime_provider_repositories
    }

    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_repository_runtime_list_creation() {
        let _model = <ProviderRepositoryRuntimeList as Default>::default();
        let _ = _model.total();
        let _ = _model.runtime_provider_repositories();
        let _ = _model.r#type();
    }

    #[test]
    fn test_provider_repository_runtime_list_serialization() {
        let model = <ProviderRepositoryRuntimeList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ProviderRepositoryRuntimeList, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
