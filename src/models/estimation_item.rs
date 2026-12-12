//! EstimationItem model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Item
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct EstimationItem {
    /// Label
    #[serde(rename = "label")]
    #[serde(default = "default_label")]
    pub label: String,
    /// Gross payable amount
    #[serde(rename = "value")]
    #[serde(default = "default_value")]
    pub value: f64,
}

fn default_label() -> String {
    "".to_string()
}

fn default_value() -> f64 {
    0.0
}

impl EstimationItem {
    /// Get label
    pub fn label(&self) -> &String {
        &self.label
    }

    /// Get value
    pub fn value(&self) -> &f64 {
        &self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimation_item_creation() {
        let _model = <EstimationItem as Default>::default();
        let _ = _model.label();
        let _ = _model.value();
    }

    #[test]
    fn test_estimation_item_serialization() {
        let model = <EstimationItem as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<EstimationItem, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
