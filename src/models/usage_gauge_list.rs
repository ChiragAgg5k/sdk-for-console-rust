//! UsageGaugeList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// usageGaugeList
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsageGaugeList {
    /// Requested interval, or an empty string for a flat aggregate.
    #[serde(rename = "interval")]
    #[serde(default = "default_interval")]
    pub interval: String,
    /// One series per requested gauge metric.
    #[serde(rename = "metrics")]
    #[serde(default = "default_metrics")]
    pub metrics: Vec<crate::models::UsageMetric>,
}

fn default_interval() -> String {
    "".to_string()
}

fn default_metrics() -> Vec<crate::models::UsageMetric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl UsageGaugeList {
    /// Get interval
    pub fn interval(&self) -> &String {
        &self.interval
    }

    /// Get metrics
    pub fn metrics(&self) -> &Vec<crate::models::UsageMetric> {
        &self.metrics
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_gauge_list_creation() {
        let _model = <UsageGaugeList as Default>::default();
        let _ = _model.interval();
        let _ = _model.metrics();
    }

    #[test]
    fn test_usage_gauge_list_serialization() {
        let model = <UsageGaugeList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsageGaugeList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
