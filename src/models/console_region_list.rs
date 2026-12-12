//! ConsoleRegionList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Regions list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ConsoleRegionList {
    /// Total number of regions that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of regions.
    #[serde(rename = "regions")]
    #[serde(default = "default_regions")]
    pub regions: Vec<crate::models::ConsoleRegion>,
}

fn default_total() -> i64 {
    0
}

fn default_regions() -> Vec<crate::models::ConsoleRegion> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl ConsoleRegionList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get regions
    pub fn regions(&self) -> &Vec<crate::models::ConsoleRegion> {
        &self.regions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_region_list_creation() {
        let _model = <ConsoleRegionList as Default>::default();
        let _ = _model.total();
        let _ = _model.regions();
    }

    #[test]
    fn test_console_region_list_serialization() {
        let model = <ConsoleRegionList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ConsoleRegionList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
