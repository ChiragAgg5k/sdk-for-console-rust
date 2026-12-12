//! SsoSignInProviderList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// SSO sign-in providers list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SsoSignInProviderList {
    /// Total number of providers that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of providers.
    #[serde(rename = "providers")]
    #[serde(default = "default_providers")]
    pub providers: Vec<crate::models::SsoSignInProvider>,
}

fn default_total() -> i64 {
    0
}

fn default_providers() -> Vec<crate::models::SsoSignInProvider> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl SsoSignInProviderList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get providers
    pub fn providers(&self) -> &Vec<crate::models::SsoSignInProvider> {
        &self.providers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sso_sign_in_provider_list_creation() {
        let _model = <SsoSignInProviderList as Default>::default();
        let _ = _model.total();
        let _ = _model.providers();
    }

    #[test]
    fn test_sso_sign_in_provider_list_serialization() {
        let model = <SsoSignInProviderList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SsoSignInProviderList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
