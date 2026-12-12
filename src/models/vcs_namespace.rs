//! VcsNamespace model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// VcsNamespace
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct VcsNamespace {
    /// VCS (Version Control System) namespace ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// VCS (Version Control System) namespace display name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// VCS (Version Control System) namespace path, used to filter repositories by
    /// namespace.
    #[serde(rename = "path")]
    #[serde(default = "default_path")]
    pub path: String,
    /// Namespace type. Either the user's personal namespace or a
    /// group/organization.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Namespace avatar URL.
    #[serde(rename = "avatarUrl")]
    #[serde(default = "default_avatar_url")]
    pub avatar_url: String,
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_path() -> String {
    "".to_string()
}

fn default_type() -> String {
    "".to_string()
}

fn default_avatar_url() -> String {
    "".to_string()
}

impl VcsNamespace {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get path
    pub fn path(&self) -> &String {
        &self.path
    }

    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Get avatar_url
    pub fn avatar_url(&self) -> &String {
        &self.avatar_url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vcs_namespace_creation() {
        let _model = <VcsNamespace as Default>::default();
        let _ = _model.id();
        let _ = _model.name();
        let _ = _model.path();
        let _ = _model.r#type();
        let _ = _model.avatar_url();
    }

    #[test]
    fn test_vcs_namespace_serialization() {
        let model = <VcsNamespace as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<VcsNamespace, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
