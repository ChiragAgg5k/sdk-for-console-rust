//! AddonPrice model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// AddonPrice
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AddonPrice {
    /// Addon key.
    #[serde(rename = "addonKey")]
    #[serde(default = "default_addon_key")]
    pub addon_key: String,
    /// Addon display name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Full monthly price of the addon.
    #[serde(rename = "monthlyPrice")]
    #[serde(default = "default_monthly_price")]
    pub monthly_price: f64,
    /// Calculated prorated amount for the current billing cycle.
    #[serde(rename = "proratedAmount")]
    #[serde(default = "default_prorated_amount")]
    pub prorated_amount: f64,
    /// Days remaining in the current billing cycle.
    #[serde(rename = "remainingDays")]
    #[serde(default = "default_remaining_days")]
    pub remaining_days: i64,
    /// Total days in the billing cycle.
    #[serde(rename = "totalCycleDays")]
    #[serde(default = "default_total_cycle_days")]
    pub total_cycle_days: i64,
    /// Currency code.
    #[serde(rename = "currency")]
    #[serde(default = "default_currency")]
    pub currency: String,
    /// When the current billing cycle ends.
    #[serde(rename = "billingCycleEnd")]
    #[serde(default = "default_billing_cycle_end")]
    pub billing_cycle_end: String,
}

fn default_addon_key() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_monthly_price() -> f64 {
    0.0
}

fn default_prorated_amount() -> f64 {
    0.0
}

fn default_remaining_days() -> i64 {
    0
}

fn default_total_cycle_days() -> i64 {
    0
}

fn default_currency() -> String {
    "USD".to_string()
}

fn default_billing_cycle_end() -> String {
    "".to_string()
}

impl AddonPrice {
    /// Get addon_key
    pub fn addon_key(&self) -> &String {
        &self.addon_key
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get monthly_price
    pub fn monthly_price(&self) -> &f64 {
        &self.monthly_price
    }

    /// Get prorated_amount
    pub fn prorated_amount(&self) -> &f64 {
        &self.prorated_amount
    }

    /// Get remaining_days
    pub fn remaining_days(&self) -> &i64 {
        &self.remaining_days
    }

    /// Get total_cycle_days
    pub fn total_cycle_days(&self) -> &i64 {
        &self.total_cycle_days
    }

    /// Get currency
    pub fn currency(&self) -> &String {
        &self.currency
    }

    /// Get billing_cycle_end
    pub fn billing_cycle_end(&self) -> &String {
        &self.billing_cycle_end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addon_price_creation() {
        let _model = <AddonPrice as Default>::default();
        let _ = _model.addon_key();
        let _ = _model.name();
        let _ = _model.monthly_price();
        let _ = _model.prorated_amount();
        let _ = _model.remaining_days();
        let _ = _model.total_cycle_days();
        let _ = _model.currency();
        let _ = _model.billing_cycle_end();
    }

    #[test]
    fn test_addon_price_serialization() {
        let model = <AddonPrice as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AddonPrice, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
