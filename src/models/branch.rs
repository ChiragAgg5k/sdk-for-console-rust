//! Branch model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Branch
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Branch {
    /// Branch Name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
}

fn default_name() -> String {
    "".to_string()
}

impl Branch {
    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_branch_creation() {
        let _model = <Branch as Default>::default();
        let _ = _model.name();
    }

    #[test]
    fn test_branch_serialization() {
        let model = <Branch as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Branch, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
