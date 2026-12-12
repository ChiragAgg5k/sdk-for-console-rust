//! AddonList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Addons list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AddonList {
    /// Total number of addons that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of addons.
    #[serde(rename = "addons")]
    #[serde(default = "default_addons")]
    pub addons: Vec<crate::models::Addon>,
}

fn default_total() -> i64 {
    0
}

fn default_addons() -> Vec<crate::models::Addon> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl AddonList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get addons
    pub fn addons(&self) -> &Vec<crate::models::Addon> {
        &self.addons
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addon_list_creation() {
        let _model = <AddonList as Default>::default();
        let _ = _model.total();
        let _ = _model.addons();
    }

    #[test]
    fn test_addon_list_serialization() {
        let model = <AddonList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AddonList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
