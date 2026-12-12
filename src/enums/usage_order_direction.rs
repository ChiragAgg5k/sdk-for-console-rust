use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum UsageOrderDirection {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    #[default]
    Desc,
}

impl UsageOrderDirection {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            UsageOrderDirection::Asc => "asc",
            UsageOrderDirection::Desc => "desc",
        }
    }
}

impl std::fmt::Display for UsageOrderDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
