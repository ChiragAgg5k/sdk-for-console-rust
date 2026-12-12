//! InvoiceList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Billing invoices list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct InvoiceList {
    /// Total number of invoices that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of invoices.
    #[serde(rename = "invoices")]
    #[serde(default = "default_invoices")]
    pub invoices: Vec<crate::models::Invoice>,
}

fn default_total() -> i64 {
    0
}

fn default_invoices() -> Vec<crate::models::Invoice> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl InvoiceList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get invoices
    pub fn invoices(&self) -> &Vec<crate::models::Invoice> {
        &self.invoices
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invoice_list_creation() {
        let _model = <InvoiceList as Default>::default();
        let _ = _model.total();
        let _ = _model.invoices();
    }

    #[test]
    fn test_invoice_list_serialization() {
        let model = <InvoiceList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<InvoiceList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
