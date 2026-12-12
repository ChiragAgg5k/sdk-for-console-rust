use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AddonKey {
    #[serde(rename = "baa")]
    #[default]
    Baa,
    #[serde(rename = "premiumgeodb")]
    Premiumgeodb,
    #[serde(rename = "premiumgeodborg")]
    Premiumgeodborg,
    #[serde(rename = "sso")]
    Sso,
    #[serde(rename = "ssoorg")]
    Ssoorg,
    #[serde(rename = "backup_recovery")]
    BackupRecovery,
    #[serde(rename = "ldap")]
    Ldap,
}

impl AddonKey {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            AddonKey::Baa => "baa",
            AddonKey::Premiumgeodb => "premiumgeodb",
            AddonKey::Premiumgeodborg => "premiumgeodborg",
            AddonKey::Sso => "sso",
            AddonKey::Ssoorg => "ssoorg",
            AddonKey::BackupRecovery => "backup_recovery",
            AddonKey::Ldap => "ldap",
        }
    }
}

impl std::fmt::Display for AddonKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
