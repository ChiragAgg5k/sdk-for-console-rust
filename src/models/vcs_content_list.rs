//! VcsContentList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// VCS Content List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct VcsContentList {
    /// Total number of contents that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of contents.
    #[serde(rename = "contents")]
    #[serde(default = "default_contents")]
    pub contents: Vec<crate::models::VcsContent>,
}

fn default_total() -> i64 {
    0
}

fn default_contents() -> Vec<crate::models::VcsContent> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl VcsContentList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get contents
    pub fn contents(&self) -> &Vec<crate::models::VcsContent> {
        &self.contents
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vcs_content_list_creation() {
        let _model = <VcsContentList as Default>::default();
        let _ = _model.total();
        let _ = _model.contents();
    }

    #[test]
    fn test_vcs_content_list_serialization() {
        let model = <VcsContentList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<VcsContentList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
