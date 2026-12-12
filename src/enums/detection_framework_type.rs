use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DetectionFrameworkType {
    #[serde(rename = "framework")]
    #[default]
    Framework,
}

impl DetectionFrameworkType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            DetectionFrameworkType::Framework => "framework",
        }
    }
}

impl std::fmt::Display for DetectionFrameworkType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
