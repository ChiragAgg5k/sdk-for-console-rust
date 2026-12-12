use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum AccountKeyScopes {
    #[serde(rename = "account")]
    #[default]
    Account,
    #[serde(rename = "teams.read")]
    TeamsRead,
    #[serde(rename = "teams.write")]
    TeamsWrite,
}

impl AccountKeyScopes {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            AccountKeyScopes::Account => "account",
            AccountKeyScopes::TeamsRead => "teams.read",
            AccountKeyScopes::TeamsWrite => "teams.write",
        }
    }
}

impl std::fmt::Display for AccountKeyScopes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
