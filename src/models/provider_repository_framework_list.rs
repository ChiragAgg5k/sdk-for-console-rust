//! ProviderRepositoryFrameworkList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Framework Provider Repositories List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ProviderRepositoryFrameworkList {
    /// Total number of frameworkProviderRepositories that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of frameworkProviderRepositories.
    #[serde(rename = "frameworkProviderRepositories")]
    #[serde(default = "default_framework_provider_repositories")]
    pub framework_provider_repositories: Vec<crate::models::ProviderRepositoryFramework>,
    /// Provider repository list type.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
}

fn default_total() -> i64 {
    0
}

fn default_framework_provider_repositories() -> Vec<crate::models::ProviderRepositoryFramework> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_type() -> String {
    "framework".to_string()
}

impl ProviderRepositoryFrameworkList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get framework_provider_repositories
    pub fn framework_provider_repositories(
        &self,
    ) -> &Vec<crate::models::ProviderRepositoryFramework> {
        &self.framework_provider_repositories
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
    fn test_provider_repository_framework_list_creation() {
        let _model = <ProviderRepositoryFrameworkList as Default>::default();
        let _ = _model.total();
        let _ = _model.framework_provider_repositories();
        let _ = _model.r#type();
    }

    #[test]
    fn test_provider_repository_framework_list_serialization() {
        let model = <ProviderRepositoryFrameworkList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ProviderRepositoryFrameworkList, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
