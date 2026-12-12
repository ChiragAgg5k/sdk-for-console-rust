//! EstimationPlanChange model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// EstimationPlanChange
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct EstimationPlanChange {
    /// Current billing plan ID
    #[serde(rename = "currentBillingPlanId")]
    #[serde(default = "default_current_billing_plan_id")]
    pub current_billing_plan_id: String,
    /// Target billing plan ID
    #[serde(rename = "targetBillingPlanId")]
    #[serde(default = "default_target_billing_plan_id")]
    pub target_billing_plan_id: String,
    /// Direction of plan change: upgrade, downgrade, or same
    #[serde(rename = "direction")]
    #[serde(default = "default_direction")]
    pub direction: String,
    /// Cost estimation details
    #[serde(rename = "estimation")]
    pub estimation: crate::models::PlanChangeEstimationDetails,
    /// Plan limits and compliance information
    #[serde(rename = "limits")]
    pub limits: crate::models::PlanChangeLimits,
}

fn default_current_billing_plan_id() -> String {
    "".to_string()
}

fn default_target_billing_plan_id() -> String {
    "".to_string()
}

fn default_direction() -> String {
    "".to_string()
}

impl EstimationPlanChange {
    /// Get current_billing_plan_id
    pub fn current_billing_plan_id(&self) -> &String {
        &self.current_billing_plan_id
    }

    /// Get target_billing_plan_id
    pub fn target_billing_plan_id(&self) -> &String {
        &self.target_billing_plan_id
    }

    /// Get direction
    pub fn direction(&self) -> &String {
        &self.direction
    }

    /// Get estimation
    pub fn estimation(&self) -> &crate::models::PlanChangeEstimationDetails {
        &self.estimation
    }

    /// Get limits
    pub fn limits(&self) -> &crate::models::PlanChangeLimits {
        &self.limits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimation_plan_change_creation() {
        let _model = <EstimationPlanChange as Default>::default();
        let _ = _model.current_billing_plan_id();
        let _ = _model.target_billing_plan_id();
        let _ = _model.direction();
        let _ = _model.estimation();
        let _ = _model.limits();
    }

    #[test]
    fn test_estimation_plan_change_serialization() {
        let model = <EstimationPlanChange as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<EstimationPlanChange, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
