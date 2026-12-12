//! Stage model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Stage
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Stage {
    /// Stage ID.
    #[serde(rename = "id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// SDK method key (namespace.name) for this stage.
    #[serde(rename = "sdk")]
    #[serde(default = "default_sdk")]
    pub sdk: String,
    /// Stage status.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// When the stage was completed or skipped, in ISO 8601 format.
    #[serde(rename = "at")]
    #[serde(default = "default_at")]
    pub at: String,
    /// Actor type when the stage was recorded.
    #[serde(rename = "actorType")]
    #[serde(default = "default_actor_type")]
    pub actor_type: String,
}

fn default_id() -> String {
    "".to_string()
}

fn default_sdk() -> String {
    "".to_string()
}

fn default_status() -> String {
    "pending".to_string()
}

fn default_at() -> String {
    "".to_string()
}

fn default_actor_type() -> String {
    "".to_string()
}

impl Stage {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get sdk
    pub fn sdk(&self) -> &String {
        &self.sdk
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get at
    pub fn at(&self) -> &String {
        &self.at
    }

    /// Get actor_type
    pub fn actor_type(&self) -> &String {
        &self.actor_type
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stage_creation() {
        let _model = <Stage as Default>::default();
        let _ = _model.id();
        let _ = _model.sdk();
        let _ = _model.status();
        let _ = _model.at();
        let _ = _model.actor_type();
    }

    #[test]
    fn test_stage_serialization() {
        let model = <Stage as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Stage, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
