//! PaymentMethodList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Payment methods list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct PaymentMethodList {
    /// Total number of paymentMethods that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of paymentMethods.
    #[serde(rename = "paymentMethods")]
    #[serde(default = "default_payment_methods")]
    pub payment_methods: Vec<crate::models::PaymentMethod>,
}

fn default_total() -> i64 {
    0
}

fn default_payment_methods() -> Vec<crate::models::PaymentMethod> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl PaymentMethodList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get payment_methods
    pub fn payment_methods(&self) -> &Vec<crate::models::PaymentMethod> {
        &self.payment_methods
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_method_list_creation() {
        let _model = <PaymentMethodList as Default>::default();
        let _ = _model.total();
        let _ = _model.payment_methods();
    }

    #[test]
    fn test_payment_method_list_serialization() {
        let model = <PaymentMethodList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<PaymentMethodList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
