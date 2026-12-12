//! ConsoleKeyScope model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Console Key Scope
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ConsoleKeyScope {
    /// Scope ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Scope description.
    #[serde(rename = "description")]
    #[serde(default = "default_description")]
    pub description: String,
    /// Scope category.
    #[serde(rename = "category")]
    #[serde(default = "default_category")]
    pub category: String,
    /// Scope is deprecated.
    #[serde(rename = "deprecated")]
    #[serde(default = "default_deprecated")]
    pub deprecated: bool,
}

fn default_id() -> String {
    "".to_string()
}

fn default_description() -> String {
    "".to_string()
}

fn default_category() -> String {
    "".to_string()
}

fn default_deprecated() -> bool {
    false
}

impl ConsoleKeyScope {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get description
    pub fn description(&self) -> &String {
        &self.description
    }

    /// Get category
    pub fn category(&self) -> &String {
        &self.category
    }

    /// Get deprecated
    pub fn deprecated(&self) -> &bool {
        &self.deprecated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_key_scope_creation() {
        let _model = <ConsoleKeyScope as Default>::default();
        let _ = _model.id();
        let _ = _model.description();
        let _ = _model.category();
        let _ = _model.deprecated();
    }

    #[test]
    fn test_console_key_scope_serialization() {
        let model = <ConsoleKeyScope as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ConsoleKeyScope, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
