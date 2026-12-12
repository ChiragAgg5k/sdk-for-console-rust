//! DomainPurchase model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// DomainPurchase
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct DomainPurchase {
    /// Purchase/invoice ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Purchase creation time in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Purchase update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Domain document ID.
    #[serde(rename = "domainId")]
    #[serde(default = "default_domain_id")]
    pub domain_id: String,
    /// Domain name.
    #[serde(rename = "domain")]
    #[serde(default = "default_domain")]
    pub domain: String,
    /// Team ID that owns the domain.
    #[serde(rename = "organizationId")]
    #[serde(default = "default_organization_id")]
    pub organization_id: String,
    /// Domain purchase status.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: crate::enums::DomainPurchaseStatus,
    /// Stripe client secret for 3DS; empty when not applicable.
    #[serde(rename = "clientSecret")]
    #[serde(default = "default_client_secret")]
    pub client_secret: String,
    /// Purchase amount.
    #[serde(rename = "amount")]
    #[serde(default = "default_amount")]
    pub amount: f64,
    /// Currency code.
    #[serde(rename = "currency")]
    #[serde(default = "default_currency")]
    pub currency: String,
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

fn default_domain_id() -> String {
    "".to_string()
}

fn default_domain() -> String {
    "".to_string()
}

fn default_organization_id() -> String {
    "".to_string()
}

fn default_status() -> crate::enums::DomainPurchaseStatus {
    serde_json::from_value(serde_json::json!("pending")).unwrap()
}

fn default_client_secret() -> String {
    "".to_string()
}

fn default_amount() -> f64 {
    0.0
}

fn default_currency() -> String {
    "USD".to_string()
}

impl DomainPurchase {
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

    /// Get domain_id
    pub fn domain_id(&self) -> &String {
        &self.domain_id
    }

    /// Get domain
    pub fn domain(&self) -> &String {
        &self.domain
    }

    /// Get organization_id
    pub fn organization_id(&self) -> &String {
        &self.organization_id
    }

    /// Get status
    pub fn status(&self) -> &crate::enums::DomainPurchaseStatus {
        &self.status
    }

    /// Get client_secret
    pub fn client_secret(&self) -> &String {
        &self.client_secret
    }

    /// Get amount
    pub fn amount(&self) -> &f64 {
        &self.amount
    }

    /// Get currency
    pub fn currency(&self) -> &String {
        &self.currency
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_purchase_creation() {
        let _model = <DomainPurchase as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.domain_id();
        let _ = _model.domain();
        let _ = _model.organization_id();
        let _ = _model.status();
        let _ = _model.client_secret();
        let _ = _model.amount();
        let _ = _model.currency();
    }

    #[test]
    fn test_domain_purchase_serialization() {
        let model = <DomainPurchase as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<DomainPurchase, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
