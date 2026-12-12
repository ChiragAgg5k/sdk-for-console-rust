use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum UsageGaugeDimension {
    #[serde(rename = "resourceId")]
    #[default]
    ResourceId,
    #[serde(rename = "teamId")]
    TeamId,
    #[serde(rename = "service")]
    Service,
    #[serde(rename = "resourceType")]
    ResourceType,
    #[serde(rename = "ordinal")]
    Ordinal,
}

impl UsageGaugeDimension {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            UsageGaugeDimension::ResourceId => "resourceId",
            UsageGaugeDimension::TeamId => "teamId",
            UsageGaugeDimension::Service => "service",
            UsageGaugeDimension::ResourceType => "resourceType",
            UsageGaugeDimension::Ordinal => "ordinal",
        }
    }
}

impl std::fmt::Display for UsageGaugeDimension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
