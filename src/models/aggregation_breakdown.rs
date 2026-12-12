//! AggregationBreakdown model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Breakdown
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AggregationBreakdown {
    /// Aggregation ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Project name
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Project region
    #[serde(rename = "region")]
    #[serde(default = "default_region")]
    pub region: String,
    /// Aggregated amount
    #[serde(rename = "amount")]
    #[serde(default = "default_amount")]
    pub amount: i64,
    ///
    #[serde(rename = "resources")]
    #[serde(default = "default_resources")]
    pub resources: Vec<crate::models::UsageResources>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_region() -> String {
    "fra".to_string()
}

fn default_amount() -> i64 {
    0
}

fn default_resources() -> Vec<crate::models::UsageResources> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl AggregationBreakdown {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get region
    pub fn region(&self) -> &String {
        &self.region
    }

    /// Get amount
    pub fn amount(&self) -> &i64 {
        &self.amount
    }

    /// Get resources
    pub fn resources(&self) -> &Vec<crate::models::UsageResources> {
        &self.resources
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aggregation_breakdown_creation() {
        let _model = <AggregationBreakdown as Default>::default();
        let _ = _model.id();
        let _ = _model.name();
        let _ = _model.region();
        let _ = _model.amount();
        let _ = _model.resources();
    }

    #[test]
    fn test_aggregation_breakdown_serialization() {
        let model = <AggregationBreakdown as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AggregationBreakdown, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
