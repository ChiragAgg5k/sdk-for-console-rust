use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum VCSDetectionType {
    #[serde(rename = "runtime")]
    #[default]
    Runtime,
    #[serde(rename = "framework")]
    Framework,
}

impl VCSDetectionType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            VCSDetectionType::Runtime => "runtime",
            VCSDetectionType::Framework => "framework",
        }
    }
}

impl std::fmt::Display for VCSDetectionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
