use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DomainPurchaseStatus {
    #[serde(rename = "pending")]
    #[default]
    Pending,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

impl DomainPurchaseStatus {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            DomainPurchaseStatus::Pending => "pending",
            DomainPurchaseStatus::Succeeded => "succeeded",
            DomainPurchaseStatus::Failed => "failed",
            DomainPurchaseStatus::Cancelled => "cancelled",
        }
    }
}

impl std::fmt::Display for DomainPurchaseStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
