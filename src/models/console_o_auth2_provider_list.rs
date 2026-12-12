//! ConsoleOAuth2ProviderList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Console OAuth2 Providers List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ConsoleOAuth2ProviderList {
    /// Total number of OAuth2 providers exposed by the server.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of OAuth2 providers, each with the parameters required to configure
    /// it.
    #[serde(rename = "oAuth2Providers")]
    #[serde(default = "default_o_auth2_providers")]
    pub o_auth2_providers: Vec<crate::models::ConsoleOAuth2Provider>,
}

fn default_total() -> i64 {
    0
}

fn default_o_auth2_providers() -> Vec<crate::models::ConsoleOAuth2Provider> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl ConsoleOAuth2ProviderList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get o_auth2_providers
    pub fn o_auth2_providers(&self) -> &Vec<crate::models::ConsoleOAuth2Provider> {
        &self.o_auth2_providers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_o_auth2_provider_list_creation() {
        let _model = <ConsoleOAuth2ProviderList as Default>::default();
        let _ = _model.total();
        let _ = _model.o_auth2_providers();
    }

    #[test]
    fn test_console_o_auth2_provider_list_serialization() {
        let model = <ConsoleOAuth2ProviderList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ConsoleOAuth2ProviderList, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
