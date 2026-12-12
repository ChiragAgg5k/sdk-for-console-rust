//! CreditAvailable model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// CreditAvailable
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct CreditAvailable {
    /// Total available credits for the organization.
    #[serde(rename = "available")]
    #[serde(default = "default_available")]
    pub available: i64,
}

fn default_available() -> i64 {
    0
}

impl CreditAvailable {
    /// Get available
    pub fn available(&self) -> &i64 {
        &self.available
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_credit_available_creation() {
        let _model = <CreditAvailable as Default>::default();
        let _ = _model.available();
    }

    #[test]
    fn test_credit_available_serialization() {
        let model = <CreditAvailable as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<CreditAvailable, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
