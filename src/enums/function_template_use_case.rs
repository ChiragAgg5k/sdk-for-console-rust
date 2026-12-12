use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum FunctionTemplateUseCase {
    #[serde(rename = "starter")]
    #[default]
    Starter,
    #[serde(rename = "databases")]
    Databases,
    #[serde(rename = "ai")]
    Ai,
    #[serde(rename = "messaging")]
    Messaging,
    #[serde(rename = "utilities")]
    Utilities,
    #[serde(rename = "dev-tools")]
    DevTools,
    #[serde(rename = "auth")]
    Auth,
    #[serde(rename = "monitoring")]
    Monitoring,
}

impl FunctionTemplateUseCase {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            FunctionTemplateUseCase::Starter => "starter",
            FunctionTemplateUseCase::Databases => "databases",
            FunctionTemplateUseCase::Ai => "ai",
            FunctionTemplateUseCase::Messaging => "messaging",
            FunctionTemplateUseCase::Utilities => "utilities",
            FunctionTemplateUseCase::DevTools => "dev-tools",
            FunctionTemplateUseCase::Auth => "auth",
            FunctionTemplateUseCase::Monitoring => "monitoring",
        }
    }
}

impl std::fmt::Display for FunctionTemplateUseCase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
