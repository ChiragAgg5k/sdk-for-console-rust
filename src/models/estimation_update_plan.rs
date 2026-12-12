//! EstimationUpdatePlan model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// UpdatePlan
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct EstimationUpdatePlan {
    /// Total amount
    #[serde(rename = "amount")]
    #[serde(default = "default_amount")]
    pub amount: f64,
    /// Gross payable amount
    #[serde(rename = "grossAmount")]
    #[serde(default = "default_gross_amount")]
    pub gross_amount: f64,
    /// Discount amount
    #[serde(rename = "discount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount: Option<f64>,
    /// Credits amount
    #[serde(rename = "credits")]
    #[serde(default = "default_credits")]
    pub credits: f64,
    /// Estimation items
    #[serde(rename = "items")]
    #[serde(default = "default_items")]
    pub items: Vec<crate::models::EstimationItem>,
    /// Estimation discount items
    #[serde(rename = "discounts")]
    #[serde(default = "default_discounts")]
    pub discounts: Vec<crate::models::EstimationItem>,
    /// Trial days
    #[serde(rename = "trialDays")]
    #[serde(default = "default_trial_days")]
    pub trial_days: i64,
    /// Trial end date
    #[serde(rename = "trialEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_end_date: Option<String>,
    /// Organization's existing credits
    #[serde(rename = "organizationCredits")]
    #[serde(default = "default_organization_credits")]
    pub organization_credits: f64,
}

fn default_amount() -> f64 {
    0.0
}

fn default_gross_amount() -> f64 {
    0.0
}

fn default_credits() -> f64 {
    0.0
}

fn default_items() -> Vec<crate::models::EstimationItem> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_discounts() -> Vec<crate::models::EstimationItem> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_trial_days() -> i64 {
    0
}

fn default_organization_credits() -> f64 {
    0.0
}

impl EstimationUpdatePlan {
    /// Get amount
    pub fn amount(&self) -> &f64 {
        &self.amount
    }

    /// Get gross_amount
    pub fn gross_amount(&self) -> &f64 {
        &self.gross_amount
    }

    /// Set discount
    pub fn set_discount(mut self, discount: f64) -> Self {
        self.discount = Some(discount);
        self
    }

    /// Get discount
    pub fn discount(&self) -> Option<&f64> {
        self.discount.as_ref()
    }

    /// Get credits
    pub fn credits(&self) -> &f64 {
        &self.credits
    }

    /// Get items
    pub fn items(&self) -> &Vec<crate::models::EstimationItem> {
        &self.items
    }

    /// Get discounts
    pub fn discounts(&self) -> &Vec<crate::models::EstimationItem> {
        &self.discounts
    }

    /// Get trial_days
    pub fn trial_days(&self) -> &i64 {
        &self.trial_days
    }

    /// Set trial_end_date
    pub fn set_trial_end_date(mut self, trial_end_date: String) -> Self {
        self.trial_end_date = Some(trial_end_date);
        self
    }

    /// Get trial_end_date
    pub fn trial_end_date(&self) -> Option<&String> {
        self.trial_end_date.as_ref()
    }

    /// Get organization_credits
    pub fn organization_credits(&self) -> &f64 {
        &self.organization_credits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimation_update_plan_creation() {
        let _model = <EstimationUpdatePlan as Default>::default();
        let _ = _model.amount();
        let _ = _model.gross_amount();
        let _ = _model.credits();
        let _ = _model.items();
        let _ = _model.discounts();
        let _ = _model.trial_days();
        let _ = _model.organization_credits();
    }

    #[test]
    fn test_estimation_update_plan_serialization() {
        let model = <EstimationUpdatePlan as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<EstimationUpdatePlan, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
