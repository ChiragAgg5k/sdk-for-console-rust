//! BillingPlanList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Billing plan list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct BillingPlanList {
    /// Total number of plans that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of plans.
    #[serde(rename = "plans")]
    #[serde(default = "default_plans")]
    pub plans: Vec<crate::models::BillingPlan>,
}

fn default_total() -> i64 {
    0
}

fn default_plans() -> Vec<crate::models::BillingPlan> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl BillingPlanList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get plans
    pub fn plans(&self) -> &Vec<crate::models::BillingPlan> {
        &self.plans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_billing_plan_list_creation() {
        let _model = <BillingPlanList as Default>::default();
        let _ = _model.total();
        let _ = _model.plans();
    }

    #[test]
    fn test_billing_plan_list_serialization() {
        let model = <BillingPlanList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<BillingPlanList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
