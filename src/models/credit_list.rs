//! CreditList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// CreditList
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct CreditList {
    /// Credits
    #[serde(rename = "credits")]
    #[serde(default = "default_credits")]
    pub credits: Vec<crate::models::Credit>,
    /// Total number of credits
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// Total available credit balance in USD
    #[serde(rename = "available")]
    #[serde(default = "default_available")]
    pub available: f64,
}

fn default_credits() -> Vec<crate::models::Credit> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_total() -> i64 {
    0
}

fn default_available() -> f64 {
    0.0
}

impl CreditList {
    /// Get credits
    pub fn credits(&self) -> &Vec<crate::models::Credit> {
        &self.credits
    }

    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get available
    pub fn available(&self) -> &f64 {
        &self.available
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_credit_list_creation() {
        let _model = <CreditList as Default>::default();
        let _ = _model.credits();
        let _ = _model.total();
        let _ = _model.available();
    }

    #[test]
    fn test_credit_list_serialization() {
        let model = <CreditList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<CreditList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
