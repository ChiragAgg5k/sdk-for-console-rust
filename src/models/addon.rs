//! Addon model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Addon
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Addon {
    /// Addon ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Addon creation time in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Addon update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Addon permissions. [Learn more about
    /// permissions](https://appwrite.io/docs/permissions).
    #[serde(rename = "$permissions")]
    #[serde(default = "default_permissions")]
    pub permissions: Vec<String>,
    /// Addon key
    #[serde(rename = "key")]
    #[serde(default = "default_key")]
    pub key: String,
    /// Resource type (organization or project)
    #[serde(rename = "resourceType")]
    #[serde(default = "default_resource_type")]
    pub resource_type: String,
    /// Resource ID
    #[serde(rename = "resourceId")]
    #[serde(default = "default_resource_id")]
    pub resource_id: String,
    /// Payment status. Possible values: pending (awaiting payment confirmation
    /// e.g. 3DS), active (payment confirmed and addon is running).
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// Current value for this billing cycle. For toggle addons: 1 (on) or 0 (off).
    /// For numeric addons: the active quantity.
    #[serde(rename = "currentValue")]
    #[serde(default = "default_current_value")]
    pub current_value: i64,
    /// Value to apply at the start of the next billing cycle. Null means no change
    /// is scheduled. For toggle addons, 0 means the addon will be removed at the
    /// next cycle.
    #[serde(rename = "nextValue")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_value: Option<i64>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_created_at() -> String {
    "".to_string()
}

fn default_updated_at() -> String {
    "".to_string()
}

fn default_permissions() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_key() -> String {
    "".to_string()
}

fn default_resource_type() -> String {
    "".to_string()
}

fn default_resource_id() -> String {
    "".to_string()
}

fn default_status() -> String {
    "active".to_string()
}

fn default_current_value() -> i64 {
    0
}

impl Addon {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get created_at
    pub fn created_at(&self) -> &String {
        &self.created_at
    }

    /// Get updated_at
    pub fn updated_at(&self) -> &String {
        &self.updated_at
    }

    /// Get permissions
    pub fn permissions(&self) -> &Vec<String> {
        &self.permissions
    }

    /// Get key
    pub fn key(&self) -> &String {
        &self.key
    }

    /// Get resource_type
    pub fn resource_type(&self) -> &String {
        &self.resource_type
    }

    /// Get resource_id
    pub fn resource_id(&self) -> &String {
        &self.resource_id
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get current_value
    pub fn current_value(&self) -> &i64 {
        &self.current_value
    }

    /// Set next_value
    pub fn set_next_value(mut self, next_value: i64) -> Self {
        self.next_value = Some(next_value);
        self
    }

    /// Get next_value
    pub fn next_value(&self) -> Option<&i64> {
        self.next_value.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addon_creation() {
        let _model = <Addon as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.permissions();
        let _ = _model.key();
        let _ = _model.resource_type();
        let _ = _model.resource_id();
        let _ = _model.status();
        let _ = _model.current_value();
    }

    #[test]
    fn test_addon_serialization() {
        let model = <Addon as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Addon, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
