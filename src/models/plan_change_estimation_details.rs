//! PlanChangeEstimationDetails model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// PlanChangeEstimationDetails
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct PlanChangeEstimationDetails {
    /// Currency code
    #[serde(rename = "currency")]
    #[serde(default = "default_currency")]
    pub currency: String,
    /// Gross amount after all discounts and credits
    #[serde(rename = "grossAmount")]
    #[serde(default = "default_gross_amount")]
    pub gross_amount: f64,
    /// Credits applied from coupon
    #[serde(rename = "credits")]
    #[serde(default = "default_credits")]
    pub credits: f64,
    /// Organization's existing credits applied
    #[serde(rename = "organizationCredits")]
    #[serde(default = "default_organization_credits")]
    pub organization_credits: f64,
    /// Discount amount from prorated invoices
    #[serde(rename = "discount")]
    #[serde(default = "default_discount")]
    pub discount: f64,
    /// Total amount before discounts and credits
    #[serde(rename = "amount")]
    #[serde(default = "default_amount")]
    pub amount: f64,
    /// Next invoice date
    #[serde(rename = "nextInvoiceDate")]
    #[serde(default = "default_next_invoice_date")]
    pub next_invoice_date: String,
    /// Line items breakdown
    #[serde(rename = "items")]
    #[serde(default = "default_items")]
    pub items: Vec<serde_json::Value>,
    /// Applied discounts breakdown
    #[serde(rename = "discounts")]
    #[serde(default = "default_discounts")]
    pub discounts: Vec<serde_json::Value>,
}

fn default_currency() -> String {
    "USD".to_string()
}

fn default_gross_amount() -> f64 {
    0.0
}

fn default_credits() -> f64 {
    0.0
}

fn default_organization_credits() -> f64 {
    0.0
}

fn default_discount() -> f64 {
    0.0
}

fn default_amount() -> f64 {
    0.0
}

fn default_next_invoice_date() -> String {
    "".to_string()
}

fn default_items() -> Vec<serde_json::Value> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_discounts() -> Vec<serde_json::Value> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl PlanChangeEstimationDetails {
    /// Get currency
    pub fn currency(&self) -> &String {
        &self.currency
    }

    /// Get gross_amount
    pub fn gross_amount(&self) -> &f64 {
        &self.gross_amount
    }

    /// Get credits
    pub fn credits(&self) -> &f64 {
        &self.credits
    }

    /// Get organization_credits
    pub fn organization_credits(&self) -> &f64 {
        &self.organization_credits
    }

    /// Get discount
    pub fn discount(&self) -> &f64 {
        &self.discount
    }

    /// Get amount
    pub fn amount(&self) -> &f64 {
        &self.amount
    }

    /// Get next_invoice_date
    pub fn next_invoice_date(&self) -> &String {
        &self.next_invoice_date
    }

    /// Get items
    pub fn items(&self) -> &Vec<serde_json::Value> {
        &self.items
    }

    /// Get discounts
    pub fn discounts(&self) -> &Vec<serde_json::Value> {
        &self.discounts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_change_estimation_details_creation() {
        let _model = <PlanChangeEstimationDetails as Default>::default();
        let _ = _model.currency();
        let _ = _model.gross_amount();
        let _ = _model.credits();
        let _ = _model.organization_credits();
        let _ = _model.discount();
        let _ = _model.amount();
        let _ = _model.next_invoice_date();
        let _ = _model.items();
        let _ = _model.discounts();
    }

    #[test]
    fn test_plan_change_estimation_details_serialization() {
        let model = <PlanChangeEstimationDetails as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<PlanChangeEstimationDetails, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
