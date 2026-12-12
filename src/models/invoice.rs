//! Invoice model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Invoice
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Invoice {
    /// Invoice ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Invoice creation time in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Invoice update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Invoice permissions. [Learn more about permissions](/docs/permissions).
    #[serde(rename = "$permissions")]
    #[serde(default = "default_permissions")]
    pub permissions: Vec<String>,
    /// Project ID
    #[serde(rename = "teamId")]
    #[serde(default = "default_team_id")]
    pub team_id: String,
    /// Aggregation ID
    #[serde(rename = "aggregationId")]
    #[serde(default = "default_aggregation_id")]
    pub aggregation_id: String,
    /// Billing plan selected. Can be one of `tier-0`, `tier-1` or `tier-2`.
    #[serde(rename = "plan")]
    #[serde(default = "default_plan")]
    pub plan: String,
    /// Recorded invoice charges and adjustments. Amounts are integer currency
    /// minor units. Empty for invoices without a saved breakdown; never
    /// reconstructed from current prices.
    #[serde(rename = "items")]
    #[serde(default = "default_items")]
    pub items: Vec<crate::models::InvoiceItem>,
    /// Usage breakdown per resource
    #[serde(rename = "usage")]
    #[serde(default = "default_usage")]
    pub usage: Vec<crate::models::UsageResources>,
    /// Invoice Amount
    #[serde(rename = "amount")]
    #[serde(default = "default_amount")]
    pub amount: f64,
    /// Tax percentage
    #[serde(rename = "tax")]
    #[serde(default = "default_tax")]
    pub tax: f64,
    /// Tax amount
    #[serde(rename = "taxAmount")]
    #[serde(default = "default_tax_amount")]
    pub tax_amount: f64,
    /// VAT percentage
    #[serde(rename = "vat")]
    #[serde(default = "default_vat")]
    pub vat: f64,
    /// VAT amount
    #[serde(rename = "vatAmount")]
    #[serde(default = "default_vat_amount")]
    pub vat_amount: f64,
    /// Gross amount after vat, tax, and discounts applied.
    #[serde(rename = "grossAmount")]
    #[serde(default = "default_gross_amount")]
    pub gross_amount: f64,
    /// Credits used.
    #[serde(rename = "creditsUsed")]
    #[serde(default = "default_credits_used")]
    pub credits_used: f64,
    /// Currency the invoice is in
    #[serde(rename = "currency")]
    #[serde(default = "default_currency")]
    pub currency: String,
    /// Client secret for processing failed payments in front-end
    #[serde(rename = "clientSecret")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    /// Invoice status
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// Invoice type. Can be one of `subscription`, `domain_purchase`,
    /// `domain_renewal`, `domain_transfer`, or `addon_*`.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Last payment error associated with the invoice
    #[serde(rename = "lastError")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    /// Invoice due date.
    #[serde(rename = "dueAt")]
    pub due_at: String,
    /// Beginning date of the invoice
    #[serde(rename = "from")]
    #[serde(default = "default_from")]
    pub from: String,
    /// End date of the invoice
    #[serde(rename = "to")]
    #[serde(default = "default_to")]
    pub to: String,
}

fn default_id() -> String {
    "".to_string()
}

fn default_created_at() -> String {
    "".to_string()
}

fn default_updated_at() -> String {
    "".to_string()
}

fn default_permissions() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_team_id() -> String {
    "".to_string()
}

fn default_aggregation_id() -> String {
    "".to_string()
}

fn default_plan() -> String {
    "tier-0".to_string()
}

fn default_items() -> Vec<crate::models::InvoiceItem> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_usage() -> Vec<crate::models::UsageResources> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_amount() -> f64 {
    0.0
}

fn default_tax() -> f64 {
    0.0
}

fn default_tax_amount() -> f64 {
    0.0
}

fn default_vat() -> f64 {
    0.0
}

fn default_vat_amount() -> f64 {
    0.0
}

fn default_gross_amount() -> f64 {
    0.0
}

fn default_credits_used() -> f64 {
    0.0
}

fn default_currency() -> String {
    "USD".to_string()
}

fn default_status() -> String {
    "".to_string()
}

fn default_type() -> String {
    "subscription".to_string()
}

fn default_from() -> String {
    "".to_string()
}

fn default_to() -> String {
    "".to_string()
}

impl Invoice {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get created_at
    pub fn created_at(&self) -> &String {
        &self.created_at
    }

    /// Get updated_at
    pub fn updated_at(&self) -> &String {
        &self.updated_at
    }

    /// Get permissions
    pub fn permissions(&self) -> &Vec<String> {
        &self.permissions
    }

    /// Get team_id
    pub fn team_id(&self) -> &String {
        &self.team_id
    }

    /// Get aggregation_id
    pub fn aggregation_id(&self) -> &String {
        &self.aggregation_id
    }

    /// Get plan
    pub fn plan(&self) -> &String {
        &self.plan
    }

    /// Get items
    pub fn items(&self) -> &Vec<crate::models::InvoiceItem> {
        &self.items
    }

    /// Get usage
    pub fn usage(&self) -> &Vec<crate::models::UsageResources> {
        &self.usage
    }

    /// Get amount
    pub fn amount(&self) -> &f64 {
        &self.amount
    }

    /// Get tax
    pub fn tax(&self) -> &f64 {
        &self.tax
    }

    /// Get tax_amount
    pub fn tax_amount(&self) -> &f64 {
        &self.tax_amount
    }

    /// Get vat
    pub fn vat(&self) -> &f64 {
        &self.vat
    }

    /// Get vat_amount
    pub fn vat_amount(&self) -> &f64 {
        &self.vat_amount
    }

    /// Get gross_amount
    pub fn gross_amount(&self) -> &f64 {
        &self.gross_amount
    }

    /// Get credits_used
    pub fn credits_used(&self) -> &f64 {
        &self.credits_used
    }

    /// Get currency
    pub fn currency(&self) -> &String {
        &self.currency
    }

    /// Set client_secret
    pub fn set_client_secret(mut self, client_secret: String) -> Self {
        self.client_secret = Some(client_secret);
        self
    }

    /// Get client_secret
    pub fn client_secret(&self) -> Option<&String> {
        self.client_secret.as_ref()
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Set last_error
    pub fn set_last_error(mut self, last_error: String) -> Self {
        self.last_error = Some(last_error);
        self
    }

    /// Get last_error
    pub fn last_error(&self) -> Option<&String> {
        self.last_error.as_ref()
    }

    /// Get due_at
    pub fn due_at(&self) -> &String {
        &self.due_at
    }

    /// Get from
    pub fn from(&self) -> &String {
        &self.from
    }

    /// Get to
    pub fn to(&self) -> &String {
        &self.to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invoice_creation() {
        let _model = <Invoice as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.permissions();
        let _ = _model.team_id();
        let _ = _model.aggregation_id();
        let _ = _model.plan();
        let _ = _model.items();
        let _ = _model.usage();
        let _ = _model.amount();
        let _ = _model.tax();
        let _ = _model.tax_amount();
        let _ = _model.vat();
        let _ = _model.vat_amount();
        let _ = _model.gross_amount();
        let _ = _model.credits_used();
        let _ = _model.currency();
        let _ = _model.status();
        let _ = _model.r#type();
        let _ = _model.due_at();
        let _ = _model.from();
        let _ = _model.to();
    }

    #[test]
    fn test_invoice_serialization() {
        let model = <Invoice as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Invoice, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
