use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Platform {
    #[serde(rename = "appwrite")]
    #[default]
    Appwrite,
    #[serde(rename = "imagine")]
    Imagine,
}

impl Platform {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            Platform::Appwrite => "appwrite",
            Platform::Imagine => "imagine",
        }
    }
}

impl std::fmt::Display for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
