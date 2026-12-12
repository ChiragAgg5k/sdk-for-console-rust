//! DomainSuggestionsList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Domain suggestions list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct DomainSuggestionsList {
    /// Total number of suggestions that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of suggestions.
    #[serde(rename = "suggestions")]
    #[serde(default = "default_suggestions")]
    pub suggestions: Vec<crate::models::DomainSuggestion>,
}

fn default_total() -> i64 {
    0
}

fn default_suggestions() -> Vec<crate::models::DomainSuggestion> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl DomainSuggestionsList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get suggestions
    pub fn suggestions(&self) -> &Vec<crate::models::DomainSuggestion> {
        &self.suggestions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_domain_suggestions_list_creation() {
        let _model = <DomainSuggestionsList as Default>::default();
        let _ = _model.total();
        let _ = _model.suggestions();
    }

    #[test]
    fn test_domain_suggestions_list_serialization() {
        let model = <DomainSuggestionsList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<DomainSuggestionsList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
