//! BillingAddressList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Billing address list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct BillingAddressList {
    /// Total number of billingAddresses that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of billingAddresses.
    #[serde(rename = "billingAddresses")]
    #[serde(default = "default_billing_addresses")]
    pub billing_addresses: Vec<crate::models::BillingAddress>,
}

fn default_total() -> i64 {
    0
}

fn default_billing_addresses() -> Vec<crate::models::BillingAddress> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl BillingAddressList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get billing_addresses
    pub fn billing_addresses(&self) -> &Vec<crate::models::BillingAddress> {
        &self.billing_addresses
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_billing_address_list_creation() {
        let _model = <BillingAddressList as Default>::default();
        let _ = _model.total();
        let _ = _model.billing_addresses();
    }

    #[test]
    fn test_billing_address_list_serialization() {
        let model = <BillingAddressList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<BillingAddressList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
