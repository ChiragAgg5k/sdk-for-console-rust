//! UsageResources model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Resource
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsageResources {
    /// Invoice name
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Invoice value
    #[serde(rename = "value")]
    #[serde(default = "default_value")]
    pub value: i64,
    /// Invoice amount
    #[serde(rename = "amount")]
    #[serde(default = "default_amount")]
    pub amount: f64,
    /// Invoice rate
    #[serde(rename = "rate")]
    #[serde(default = "default_rate")]
    pub rate: f64,
    /// Invoice description
    #[serde(rename = "desc")]
    #[serde(default = "default_desc")]
    pub desc: String,
    /// Resource ID
    #[serde(rename = "resourceId")]
    #[serde(default = "default_resource_id")]
    pub resource_id: String,
    /// Dedicated database engine type for per-database line items (e.g.
    /// postgresql). Empty for other resources.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Dedicated database specification slug for per-database line items (e.g.
    /// s-2vcpu-2gb). Empty for other resources.
    #[serde(rename = "specification")]
    #[serde(default = "default_specification")]
    pub specification: String,
}

fn default_name() -> String {
    "".to_string()
}

fn default_value() -> i64 {
    0
}

fn default_amount() -> f64 {
    0.0
}

fn default_rate() -> f64 {
    0.0
}

fn default_desc() -> String {
    "".to_string()
}

fn default_resource_id() -> String {
    "".to_string()
}

fn default_type() -> String {
    "".to_string()
}

fn default_specification() -> String {
    "".to_string()
}

impl UsageResources {
    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get value
    pub fn value(&self) -> &i64 {
        &self.value
    }

    /// Get amount
    pub fn amount(&self) -> &f64 {
        &self.amount
    }

    /// Get rate
    pub fn rate(&self) -> &f64 {
        &self.rate
    }

    /// Get desc
    pub fn desc(&self) -> &String {
        &self.desc
    }

    /// Get resource_id
    pub fn resource_id(&self) -> &String {
        &self.resource_id
    }

    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Get specification
    pub fn specification(&self) -> &String {
        &self.specification
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_resources_creation() {
        let _model = <UsageResources as Default>::default();
        let _ = _model.name();
        let _ = _model.value();
        let _ = _model.amount();
        let _ = _model.rate();
        let _ = _model.desc();
        let _ = _model.resource_id();
        let _ = _model.r#type();
        let _ = _model.specification();
    }

    #[test]
    fn test_usage_resources_serialization() {
        let model = <UsageResources as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsageResources, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
