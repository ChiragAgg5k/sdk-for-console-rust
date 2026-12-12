//! SsoSignInProvider model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// SSOSignInProvider
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SsoSignInProvider {
    /// Identity provider ID, passed to `account.createSSOSession`.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Name of the identity provider, shown on the sign-in page.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

impl SsoSignInProvider {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sso_sign_in_provider_creation() {
        let _model = <SsoSignInProvider as Default>::default();
        let _ = _model.id();
        let _ = _model.name();
    }

    #[test]
    fn test_sso_sign_in_provider_serialization() {
        let model = <SsoSignInProvider as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SsoSignInProvider, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
