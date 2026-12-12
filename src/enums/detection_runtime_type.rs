use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DetectionRuntimeType {
    #[serde(rename = "runtime")]
    #[default]
    Runtime,
}

impl DetectionRuntimeType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            DetectionRuntimeType::Runtime => "runtime",
        }
    }
}

impl std::fmt::Display for DetectionRuntimeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
