//! ConsoleOAuth2ProviderParameter model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Console OAuth2 Provider Parameter
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ConsoleOAuth2ProviderParameter {
    /// Parameter ID. Maps to the request body field used by the project OAuth2
    /// update endpoint (e.g. `clientId`, `appKey`, `tenant`).
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Verbose, user-facing parameter name as shown in the provider's own
    /// dashboard. Includes alternate names when the provider exposes more than
    /// one.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Example value for this parameter.
    #[serde(rename = "example")]
    #[serde(default = "default_example")]
    pub example: String,
    /// Optional hint for this parameter, typically calling out a common wrong
    /// value. Empty string when no hint is set.
    #[serde(rename = "hint")]
    #[serde(default = "default_hint")]
    pub hint: String,
    /// Value type the project OAuth2 update endpoint accepts for this parameter:
    /// `string`, `integer`, `boolean` or `array`.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: crate::enums::ConsoleOAuth2ProviderParameterType,
    /// Allowed values for this parameter, or for each item when `type` is `array`.
    /// Empty when any value is accepted.
    #[serde(rename = "values")]
    #[serde(default = "default_values")]
    pub values: Vec<String>,
    /// Maximum number of items accepted when `type` is `array`. 0 when there is no
    /// limit.
    #[serde(rename = "max")]
    #[serde(default = "default_max")]
    pub max: i64,
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_example() -> String {
    "".to_string()
}

fn default_hint() -> String {
    "".to_string()
}

fn default_type() -> crate::enums::ConsoleOAuth2ProviderParameterType {
    serde_json::from_value(serde_json::json!("string")).unwrap()
}

fn default_values() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_max() -> i64 {
    0
}

impl ConsoleOAuth2ProviderParameter {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get example
    pub fn example(&self) -> &String {
        &self.example
    }

    /// Get hint
    pub fn hint(&self) -> &String {
        &self.hint
    }

    /// Get r#type
    pub fn r#type(&self) -> &crate::enums::ConsoleOAuth2ProviderParameterType {
        &self.r#type
    }

    /// Get values
    pub fn values(&self) -> &Vec<String> {
        &self.values
    }

    /// Get max
    pub fn max(&self) -> &i64 {
        &self.max
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_o_auth2_provider_parameter_creation() {
        let _model = <ConsoleOAuth2ProviderParameter as Default>::default();
        let _ = _model.id();
        let _ = _model.name();
        let _ = _model.example();
        let _ = _model.hint();
        let _ = _model.r#type();
        let _ = _model.values();
        let _ = _model.max();
    }

    #[test]
    fn test_console_o_auth2_provider_parameter_serialization() {
        let model = <ConsoleOAuth2ProviderParameter as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ConsoleOAuth2ProviderParameter, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
