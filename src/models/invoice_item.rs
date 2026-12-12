//! InvoiceItem model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// InvoiceItem
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct InvoiceItem {
    /// Recorded line type: plan, usage, addon, discount, credit, rounding or
    /// legacy.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Description recorded when the line was priced.
    #[serde(rename = "description")]
    #[serde(default = "default_description")]
    pub description: String,
    /// Signed amount in currency minor units, including any recorded tax
    /// allocation.
    #[serde(rename = "amount")]
    #[serde(default = "default_amount")]
    pub amount: i64,
    /// Usage resource identifier.
    #[serde(rename = "resourceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// Project identifier; null for organization charges.
    #[serde(rename = "projectId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Plan used to price this line.
    #[serde(rename = "planId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<String>,
    /// Recorded usage quantity, when available.
    #[serde(rename = "quantity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    /// Beginning of the service period for this line.
    #[serde(rename = "from")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// End of the service period for this line.
    #[serde(rename = "to")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

fn default_type() -> String {
    "".to_string()
}

fn default_description() -> String {
    "".to_string()
}

fn default_amount() -> i64 {
    0
}

impl InvoiceItem {
    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Get description
    pub fn description(&self) -> &String {
        &self.description
    }

    /// Get amount
    pub fn amount(&self) -> &i64 {
        &self.amount
    }

    /// Set resource_id
    pub fn set_resource_id(mut self, resource_id: String) -> Self {
        self.resource_id = Some(resource_id);
        self
    }

    /// Get resource_id
    pub fn resource_id(&self) -> Option<&String> {
        self.resource_id.as_ref()
    }

    /// Set project_id
    pub fn set_project_id(mut self, project_id: String) -> Self {
        self.project_id = Some(project_id);
        self
    }

    /// Get project_id
    pub fn project_id(&self) -> Option<&String> {
        self.project_id.as_ref()
    }

    /// Set plan_id
    pub fn set_plan_id(mut self, plan_id: String) -> Self {
        self.plan_id = Some(plan_id);
        self
    }

    /// Get plan_id
    pub fn plan_id(&self) -> Option<&String> {
        self.plan_id.as_ref()
    }

    /// Set quantity
    pub fn set_quantity(mut self, quantity: f64) -> Self {
        self.quantity = Some(quantity);
        self
    }

    /// Get quantity
    pub fn quantity(&self) -> Option<&f64> {
        self.quantity.as_ref()
    }

    /// Set from
    pub fn set_from(mut self, from: String) -> Self {
        self.from = Some(from);
        self
    }

    /// Get from
    pub fn from(&self) -> Option<&String> {
        self.from.as_ref()
    }

    /// Set to
    pub fn set_to(mut self, to: String) -> Self {
        self.to = Some(to);
        self
    }

    /// Get to
    pub fn to(&self) -> Option<&String> {
        self.to.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invoice_item_creation() {
        let _model = <InvoiceItem as Default>::default();
        let _ = _model.r#type();
        let _ = _model.description();
        let _ = _model.amount();
    }

    #[test]
    fn test_invoice_item_serialization() {
        let model = <InvoiceItem as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<InvoiceItem, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
