//! VcsNamespaceList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// VCS Namespaces List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct VcsNamespaceList {
    /// Total number of namespaces that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of namespaces.
    #[serde(rename = "namespaces")]
    #[serde(default = "default_namespaces")]
    pub namespaces: Vec<crate::models::VcsNamespace>,
}

fn default_total() -> i64 {
    0
}

fn default_namespaces() -> Vec<crate::models::VcsNamespace> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl VcsNamespaceList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get namespaces
    pub fn namespaces(&self) -> &Vec<crate::models::VcsNamespace> {
        &self.namespaces
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vcs_namespace_list_creation() {
        let _model = <VcsNamespaceList as Default>::default();
        let _ = _model.total();
        let _ = _model.namespaces();
    }

    #[test]
    fn test_vcs_namespace_list_serialization() {
        let model = <VcsNamespaceList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<VcsNamespaceList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
