//! PostgresExtensionList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Postgres extensions list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct PostgresExtensionList {
    /// Total number of extensions that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of extensions.
    #[serde(rename = "extensions")]
    #[serde(default = "default_extensions")]
    pub extensions: Vec<crate::models::PostgresExtension>,
}

fn default_total() -> i64 {
    0
}

fn default_extensions() -> Vec<crate::models::PostgresExtension> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl PostgresExtensionList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get extensions
    pub fn extensions(&self) -> &Vec<crate::models::PostgresExtension> {
        &self.extensions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_postgres_extension_list_creation() {
        let _model = <PostgresExtensionList as Default>::default();
        let _ = _model.total();
        let _ = _model.extensions();
    }

    #[test]
    fn test_postgres_extension_list_serialization() {
        let model = <PostgresExtensionList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<PostgresExtensionList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
