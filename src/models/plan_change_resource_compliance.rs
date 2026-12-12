//! PlanChangeResourceCompliance model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// PlanChangeResourceCompliance
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct PlanChangeResourceCompliance {
    /// Resource type
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Current usage count
    #[serde(rename = "currentUsage")]
    #[serde(default = "default_current_usage")]
    pub current_usage: i64,
    /// Allowed limit in target plan
    #[serde(rename = "limit")]
    #[serde(default = "default_limit")]
    pub limit: i64,
    /// Compliance status. Either `over_limit` or `within_limit`.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// Number of resources exceeding the limit
    #[serde(rename = "excess")]
    #[serde(default = "default_excess")]
    pub excess: i64,
    /// Suggestion for resolving the compliance issue. Empty when the resource is
    /// within limits.
    #[serde(rename = "resolutionHint")]
    #[serde(default = "default_resolution_hint")]
    pub resolution_hint: String,
}

fn default_type() -> String {
    "".to_string()
}

fn default_current_usage() -> i64 {
    0
}

fn default_limit() -> i64 {
    0
}

fn default_status() -> String {
    "".to_string()
}

fn default_excess() -> i64 {
    0
}

fn default_resolution_hint() -> String {
    "".to_string()
}

impl PlanChangeResourceCompliance {
    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Get current_usage
    pub fn current_usage(&self) -> &i64 {
        &self.current_usage
    }

    /// Get limit
    pub fn limit(&self) -> &i64 {
        &self.limit
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get excess
    pub fn excess(&self) -> &i64 {
        &self.excess
    }

    /// Get resolution_hint
    pub fn resolution_hint(&self) -> &String {
        &self.resolution_hint
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_change_resource_compliance_creation() {
        let _model = <PlanChangeResourceCompliance as Default>::default();
        let _ = _model.r#type();
        let _ = _model.current_usage();
        let _ = _model.limit();
        let _ = _model.status();
        let _ = _model.excess();
        let _ = _model.resolution_hint();
    }

    #[test]
    fn test_plan_change_resource_compliance_serialization() {
        let model = <PlanChangeResourceCompliance as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<PlanChangeResourceCompliance, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
