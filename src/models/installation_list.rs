//! InstallationList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Installations List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct InstallationList {
    /// Total number of installations that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of installations.
    #[serde(rename = "installations")]
    #[serde(default = "default_installations")]
    pub installations: Vec<crate::models::Installation>,
}

fn default_total() -> i64 {
    0
}

fn default_installations() -> Vec<crate::models::Installation> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl InstallationList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get installations
    pub fn installations(&self) -> &Vec<crate::models::Installation> {
        &self.installations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_installation_list_creation() {
        let _model = <InstallationList as Default>::default();
        let _ = _model.total();
        let _ = _model.installations();
    }

    #[test]
    fn test_installation_list_serialization() {
        let model = <InstallationList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<InstallationList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
