//! BranchList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Branches List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct BranchList {
    /// Total number of branches that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of branches.
    #[serde(rename = "branches")]
    #[serde(default = "default_branches")]
    pub branches: Vec<crate::models::Branch>,
}

fn default_total() -> i64 {
    0
}

fn default_branches() -> Vec<crate::models::Branch> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl BranchList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get branches
    pub fn branches(&self) -> &Vec<crate::models::Branch> {
        &self.branches
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_branch_list_creation() {
        let _model = <BranchList as Default>::default();
        let _ = _model.total();
        let _ = _model.branches();
    }

    #[test]
    fn test_branch_list_serialization() {
        let model = <BranchList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<BranchList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
