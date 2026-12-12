use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ConsoleResourceType {
    #[serde(rename = "rules")]
    #[default]
    Rules,
}

impl ConsoleResourceType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            ConsoleResourceType::Rules => "rules",
        }
    }
}

impl std::fmt::Display for ConsoleResourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
