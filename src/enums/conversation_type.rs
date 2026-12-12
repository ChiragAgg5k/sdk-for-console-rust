use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ConversationType {
    #[serde(rename = "support")]
    #[default]
    Support,
    #[serde(rename = "feedback")]
    Feedback,
    #[serde(rename = "docs")]
    Docs,
    #[serde(rename = "enterprise")]
    Enterprise,
    #[serde(rename = "startup")]
    Startup,
    #[serde(rename = "partner")]
    Partner,
    #[serde(rename = "sponsorship")]
    Sponsorship,
    #[serde(rename = "mcp")]
    Mcp,
}

impl ConversationType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            ConversationType::Support => "support",
            ConversationType::Feedback => "feedback",
            ConversationType::Docs => "docs",
            ConversationType::Enterprise => "enterprise",
            ConversationType::Startup => "startup",
            ConversationType::Partner => "partner",
            ConversationType::Sponsorship => "sponsorship",
            ConversationType::Mcp => "mcp",
        }
    }
}

impl std::fmt::Display for ConversationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
