//! DomainSuggestion model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// DomainSuggestion
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct DomainSuggestion {
    /// Domain suggestion.
    #[serde(rename = "domain")]
    #[serde(default = "default_domain")]
    pub domain: String,
    /// Is the domain premium?
    #[serde(rename = "premium")]
    #[serde(default = "default_premium")]
    pub premium: bool,
    /// Domain price.
    #[serde(rename = "price")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<f64>,
    /// Is the domain available?
    #[serde(rename = "available")]
    #[serde(default = "default_available")]
    pub available: bool,
}

fn default_domain() -> String {
    "".to_string()
}

fn default_premium() -> bool {
    false
}

fn default_available() -> bool {
    false
}

impl DomainSuggestion {
    /// Get domain
    pub fn domain(&self) -> &String {
        &self.domain
    }

    /// Get premium
    pub fn premium(&self) -> &bool {
        &self.premium
    }

    /// Set price
    pub fn set_price(mut self, price: f64) -> Self {
        self.price = Some(price);
        self
    }

    /// Get price
    pub fn price(&self) -> Option<&f64> {
        self.price.as_ref()
    }

    /// Get available
    pub fn available(&self) -> &bool {
        &self.available
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_suggestion_creation() {
        let _model = <DomainSuggestion as Default>::default();
        let _ = _model.domain();
        let _ = _model.premium();
        let _ = _model.available();
    }

    #[test]
    fn test_domain_suggestion_serialization() {
        let model = <DomainSuggestion as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<DomainSuggestion, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
