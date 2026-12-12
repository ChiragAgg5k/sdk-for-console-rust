//! AggregationTeamList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Aggregation team list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AggregationTeamList {
    /// Total number of aggregations that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of aggregations.
    #[serde(rename = "aggregations")]
    #[serde(default = "default_aggregations")]
    pub aggregations: Vec<crate::models::AggregationTeam>,
}

fn default_total() -> i64 {
    0
}

fn default_aggregations() -> Vec<crate::models::AggregationTeam> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl AggregationTeamList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get aggregations
    pub fn aggregations(&self) -> &Vec<crate::models::AggregationTeam> {
        &self.aggregations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aggregation_team_list_creation() {
        let _model = <AggregationTeamList as Default>::default();
        let _ = _model.total();
        let _ = _model.aggregations();
    }

    #[test]
    fn test_aggregation_team_list_serialization() {
        let model = <AggregationTeamList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AggregationTeamList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
