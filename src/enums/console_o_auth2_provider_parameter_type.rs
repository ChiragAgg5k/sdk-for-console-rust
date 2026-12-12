use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ConsoleOAuth2ProviderParameterType {
    #[serde(rename = "string")]
    #[default]
    String,
    #[serde(rename = "integer")]
    Integer,
    #[serde(rename = "boolean")]
    Boolean,
    #[serde(rename = "array")]
    Array,
}

impl ConsoleOAuth2ProviderParameterType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            ConsoleOAuth2ProviderParameterType::String => "string",
            ConsoleOAuth2ProviderParameterType::Integer => "integer",
            ConsoleOAuth2ProviderParameterType::Boolean => "boolean",
            ConsoleOAuth2ProviderParameterType::Array => "array",
        }
    }
}

impl std::fmt::Display for ConsoleOAuth2ProviderParameterType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
