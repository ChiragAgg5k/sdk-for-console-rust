//! VcsContent model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// VcsContents
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct VcsContent {
    /// Content size in bytes. Only files have size, and for directories, 0 is
    /// returned.
    #[serde(rename = "size")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    /// If a content is a directory. Directories can be used to check nested
    /// contents.
    #[serde(rename = "isDirectory")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_directory: Option<bool>,
    /// Name of directory or file.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
}

fn default_name() -> String {
    "".to_string()
}

impl VcsContent {
    /// Set size
    pub fn set_size(mut self, size: i64) -> Self {
        self.size = Some(size);
        self
    }

    /// Get size
    pub fn size(&self) -> Option<&i64> {
        self.size.as_ref()
    }

    /// Set is_directory
    pub fn set_is_directory(mut self, is_directory: bool) -> Self {
        self.is_directory = Some(is_directory);
        self
    }

    /// Get is_directory
    pub fn is_directory(&self) -> Option<&bool> {
        self.is_directory.as_ref()
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vcs_content_creation() {
        let _model = <VcsContent as Default>::default();
        let _ = _model.name();
    }

    #[test]
    fn test_vcs_content_serialization() {
        let model = <VcsContent as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<VcsContent, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
