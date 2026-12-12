//! ConsoleKeyScopeList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Console Key Scopes List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ConsoleKeyScopeList {
    /// Total number of key scopes exposed by the server.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of key scopes, each with its ID and description.
    #[serde(rename = "scopes")]
    #[serde(default = "default_scopes")]
    pub scopes: Vec<crate::models::ConsoleKeyScope>,
}

fn default_total() -> i64 {
    0
}

fn default_scopes() -> Vec<crate::models::ConsoleKeyScope> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl ConsoleKeyScopeList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get scopes
    pub fn scopes(&self) -> &Vec<crate::models::ConsoleKeyScope> {
        &self.scopes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_key_scope_list_creation() {
        let _model = <ConsoleKeyScopeList as Default>::default();
        let _ = _model.total();
        let _ = _model.scopes();
    }

    #[test]
    fn test_console_key_scope_list_serialization() {
        let model = <ConsoleKeyScopeList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ConsoleKeyScopeList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
