//! Roles model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Roles
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Roles {
    /// Array of scopes accessible to current user.
    #[serde(rename = "scopes")]
    #[serde(default = "default_scopes")]
    pub scopes: Vec<String>,
    /// Array of roles assigned to current user.
    #[serde(rename = "roles")]
    #[serde(default = "default_roles")]
    pub roles: Vec<String>,
}

fn default_scopes() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_roles() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl Roles {
    /// Get scopes
    pub fn scopes(&self) -> &Vec<String> {
        &self.scopes
    }

    /// Get roles
    pub fn roles(&self) -> &Vec<String> {
        &self.roles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roles_creation() {
        let _model = <Roles as Default>::default();
        let _ = _model.scopes();
        let _ = _model.roles();
    }

    #[test]
    fn test_roles_serialization() {
        let model = <Roles as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Roles, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
