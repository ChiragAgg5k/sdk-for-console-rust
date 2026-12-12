use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DomainSuggestionType {
    #[serde(rename = "premium")]
    #[default]
    Premium,
    #[serde(rename = "suggestion")]
    Suggestion,
}

impl DomainSuggestionType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            DomainSuggestionType::Premium => "premium",
            DomainSuggestionType::Suggestion => "suggestion",
        }
    }
}

impl std::fmt::Display for DomainSuggestionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
