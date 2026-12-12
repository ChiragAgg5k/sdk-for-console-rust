use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum UsageOrderBy {
    #[serde(rename = "time")]
    #[default]
    Time,
    #[serde(rename = "value")]
    Value,
}

impl UsageOrderBy {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            UsageOrderBy::Time => "time",
            UsageOrderBy::Value => "value",
        }
    }
}

impl std::fmt::Display for UsageOrderBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
