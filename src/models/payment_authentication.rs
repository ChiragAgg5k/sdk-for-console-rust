//! PaymentAuthentication model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// PaymentAuthentication
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct PaymentAuthentication {
    /// Message for the end user to show on Console.
    #[serde(rename = "message")]
    #[serde(default = "default_message")]
    pub message: String,
    /// Stripe client secret to use for validation.
    #[serde(rename = "clientSecret")]
    #[serde(default = "default_client_secret")]
    pub client_secret: String,
    /// Organization ID for which the payment authentication is needed.
    #[serde(rename = "organizationId")]
    #[serde(default = "default_organization_id")]
    pub organization_id: String,
    /// Invoice ID against which the payment needs to be validated.
    #[serde(rename = "invoiceId")]
    #[serde(default = "default_invoice_id")]
    pub invoice_id: String,
    /// Addon ID to use when calling the addon validate endpoint. Empty when
    /// authentication is not for an addon.
    #[serde(rename = "addonId")]
    #[serde(default = "default_addon_id")]
    pub addon_id: String,
    /// Project ID for project-level addon payments. Empty for organization-level
    /// addons.
    #[serde(rename = "projectId")]
    #[serde(default = "default_project_id")]
    pub project_id: String,
}

fn default_message() -> String {
    "Your payment requires authentication".to_string()
}

fn default_client_secret() -> String {
    "".to_string()
}

fn default_organization_id() -> String {
    "".to_string()
}

fn default_invoice_id() -> String {
    "".to_string()
}

fn default_addon_id() -> String {
    "".to_string()
}

fn default_project_id() -> String {
    "".to_string()
}

impl PaymentAuthentication {
    /// Get message
    pub fn message(&self) -> &String {
        &self.message
    }

    /// Get client_secret
    pub fn client_secret(&self) -> &String {
        &self.client_secret
    }

    /// Get organization_id
    pub fn organization_id(&self) -> &String {
        &self.organization_id
    }

    /// Get invoice_id
    pub fn invoice_id(&self) -> &String {
        &self.invoice_id
    }

    /// Get addon_id
    pub fn addon_id(&self) -> &String {
        &self.addon_id
    }

    /// Get project_id
    pub fn project_id(&self) -> &String {
        &self.project_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_payment_authentication_creation() {
        let _model = <PaymentAuthentication as Default>::default();
        let _ = _model.message();
        let _ = _model.client_secret();
        let _ = _model.organization_id();
        let _ = _model.invoice_id();
        let _ = _model.addon_id();
        let _ = _model.project_id();
    }

    #[test]
    fn test_payment_authentication_serialization() {
        let model = <PaymentAuthentication as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<PaymentAuthentication, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
