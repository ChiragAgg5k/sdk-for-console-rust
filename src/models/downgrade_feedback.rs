//! DowngradeFeedback model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Downgrade Feedback
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct DowngradeFeedback {
    /// Feedback ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Feedback creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Feedback update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Feedback reason
    #[serde(rename = "title")]
    #[serde(default = "default_title")]
    pub title: String,
    /// Feedback message
    #[serde(rename = "message")]
    #[serde(default = "default_message")]
    pub message: String,
    /// Plan ID downgrading from
    #[serde(rename = "fromPlanId")]
    #[serde(default = "default_from_plan_id")]
    pub from_plan_id: String,
    /// Plan ID downgrading to
    #[serde(rename = "toPlanId")]
    #[serde(default = "default_to_plan_id")]
    pub to_plan_id: String,
    /// Organization ID
    #[serde(rename = "teamId")]
    #[serde(default = "default_team_id")]
    pub team_id: String,
    /// User ID who submitted feedback
    #[serde(rename = "userId")]
    #[serde(default = "default_user_id")]
    pub user_id: String,
    /// Console version
    #[serde(rename = "version")]
    #[serde(default = "default_version")]
    pub version: String,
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

fn default_title() -> String {
    "".to_string()
}

fn default_message() -> String {
    "".to_string()
}

fn default_from_plan_id() -> String {
    "".to_string()
}

fn default_to_plan_id() -> String {
    "".to_string()
}

fn default_team_id() -> String {
    "".to_string()
}

fn default_user_id() -> String {
    "".to_string()
}

fn default_version() -> String {
    "".to_string()
}

impl DowngradeFeedback {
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

    /// Get title
    pub fn title(&self) -> &String {
        &self.title
    }

    /// Get message
    pub fn message(&self) -> &String {
        &self.message
    }

    /// Get from_plan_id
    pub fn from_plan_id(&self) -> &String {
        &self.from_plan_id
    }

    /// Get to_plan_id
    pub fn to_plan_id(&self) -> &String {
        &self.to_plan_id
    }

    /// Get team_id
    pub fn team_id(&self) -> &String {
        &self.team_id
    }

    /// Get user_id
    pub fn user_id(&self) -> &String {
        &self.user_id
    }

    /// Get version
    pub fn version(&self) -> &String {
        &self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_downgrade_feedback_creation() {
        let _model = <DowngradeFeedback as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.title();
        let _ = _model.message();
        let _ = _model.from_plan_id();
        let _ = _model.to_plan_id();
        let _ = _model.team_id();
        let _ = _model.user_id();
        let _ = _model.version();
    }

    #[test]
    fn test_downgrade_feedback_serialization() {
        let model = <DowngradeFeedback as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<DowngradeFeedback, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
