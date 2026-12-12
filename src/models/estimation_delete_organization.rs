//! EstimationDeleteOrganization model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// DeleteOrganization
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct EstimationDeleteOrganization {
    /// List of unpaid invoices
    #[serde(rename = "unpaidInvoices")]
    #[serde(default = "default_unpaid_invoices")]
    pub unpaid_invoices: Vec<crate::models::Invoice>,
}

fn default_unpaid_invoices() -> Vec<crate::models::Invoice> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl EstimationDeleteOrganization {
    /// Get unpaid_invoices
    pub fn unpaid_invoices(&self) -> &Vec<crate::models::Invoice> {
        &self.unpaid_invoices
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_estimation_delete_organization_creation() {
        let _model = <EstimationDeleteOrganization as Default>::default();
        let _ = _model.unpaid_invoices();
    }

    #[test]
    fn test_estimation_delete_organization_serialization() {
        let model = <EstimationDeleteOrganization as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<EstimationDeleteOrganization, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
