//! ConsoleOAuth2Provider model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Console OAuth2 Provider
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ConsoleOAuth2Provider {
    /// OAuth2 provider ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// List of parameters required to configure this OAuth2 provider.
    #[serde(rename = "parameters")]
    #[serde(default = "default_parameters")]
    pub parameters: Vec<crate::models::ConsoleOAuth2ProviderParameter>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_parameters() -> Vec<crate::models::ConsoleOAuth2ProviderParameter> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl ConsoleOAuth2Provider {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get parameters
    pub fn parameters(&self) -> &Vec<crate::models::ConsoleOAuth2ProviderParameter> {
        &self.parameters
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_o_auth2_provider_creation() {
        let _model = <ConsoleOAuth2Provider as Default>::default();
        let _ = _model.id();
        let _ = _model.parameters();
    }

    #[test]
    fn test_console_o_auth2_provider_serialization() {
        let model = <ConsoleOAuth2Provider as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ConsoleOAuth2Provider, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
