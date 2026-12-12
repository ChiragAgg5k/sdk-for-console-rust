//! DomainTransferOut model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// domainTransferOut
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct DomainTransferOut {
    /// Domain transfer authorization code.
    #[serde(rename = "authCode")]
    #[serde(default = "default_auth_code")]
    pub auth_code: String,
}

fn default_auth_code() -> String {
    "".to_string()
}

impl DomainTransferOut {
    /// Get auth_code
    pub fn auth_code(&self) -> &String {
        &self.auth_code
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_transfer_out_creation() {
        let _model = <DomainTransferOut as Default>::default();
        let _ = _model.auth_code();
    }

    #[test]
    fn test_domain_transfer_out_serialization() {
        let model = <DomainTransferOut as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<DomainTransferOut, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
