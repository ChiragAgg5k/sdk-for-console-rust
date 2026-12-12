//! UsageMetric model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// usageMetric
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsageMetric {
    /// Metric key this series describes.
    #[serde(rename = "metric")]
    #[serde(default = "default_metric")]
    pub metric: String,
    /// Data points in the requested order.
    #[serde(rename = "points")]
    #[serde(default = "default_points")]
    pub points: Vec<crate::models::UsageDataPoint>,
}

fn default_metric() -> String {
    "".to_string()
}

fn default_points() -> Vec<crate::models::UsageDataPoint> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl UsageMetric {
    /// Get metric
    pub fn metric(&self) -> &String {
        &self.metric
    }

    /// Get points
    pub fn points(&self) -> &Vec<crate::models::UsageDataPoint> {
        &self.points
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_metric_creation() {
        let _model = <UsageMetric as Default>::default();
        let _ = _model.metric();
        let _ = _model.points();
    }

    #[test]
    fn test_usage_metric_serialization() {
        let model = <UsageMetric as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsageMetric, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
