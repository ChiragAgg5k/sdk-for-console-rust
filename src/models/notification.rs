//! Notification model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Notification
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Notification {
    /// Notification ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Notification creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Notification update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Stable message ID used for dedup.
    #[serde(rename = "messageId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<String>,
    /// Notification type: info, warning, error. A monitor alert's notification
    /// takes its severity, which can also be critical.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Channel: email, sms, push, console, webhook.
    #[serde(rename = "channel")]
    #[serde(default = "default_channel")]
    pub channel: String,
    /// Resource type this notification is addressed to.
    #[serde(rename = "resourceType")]
    #[serde(default = "default_resource_type")]
    pub resource_type: String,
    /// Resource ID this notification is addressed to.
    #[serde(rename = "resourceId")]
    #[serde(default = "default_resource_id")]
    pub resource_id: String,
    /// Parent resource type for the notification.
    #[serde(rename = "parentResourceType")]
    #[serde(default = "default_parent_resource_type")]
    pub parent_resource_type: String,
    /// Parent resource ID for the notification.
    #[serde(rename = "parentResourceId")]
    #[serde(default = "default_parent_resource_id")]
    pub parent_resource_id: String,
    /// Project the notification pertains to.
    #[serde(rename = "projectId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// Organization the notification pertains to. Empty when the notification is
    /// not about an organization.
    #[serde(rename = "teamId")]
    #[serde(default = "default_team_id")]
    pub team_id: String,
    /// Kind of thing the notification is about, such as alerts. Empty when it is
    /// about nothing that changes.
    #[serde(rename = "subjectType")]
    #[serde(default = "default_subject_type")]
    pub subject_type: String,
    /// ID of the thing the notification is about. Each later change to it updates
    /// this notification. Empty when subjectType is empty.
    #[serde(rename = "subjectId")]
    #[serde(default = "default_subject_id")]
    pub subject_id: String,
    /// Where the subject stands: firing, acknowledged or resolved for an alert.
    /// Empty when subjectType is empty.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// Notification title.
    #[serde(rename = "title")]
    #[serde(default = "default_title")]
    pub title: String,
    /// Notification body.
    #[serde(rename = "body")]
    #[serde(default = "default_body")]
    pub body: String,
    /// Whether the notification has been read.
    #[serde(rename = "read")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read: Option<bool>,
    /// First time the notification was viewed from a notification logo.
    #[serde(rename = "firstSeen")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen: Option<String>,
    /// Most recent time the notification was viewed from a notification logo.
    #[serde(rename = "lastSeen")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<String>,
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

fn default_type() -> String {
    "info".to_string()
}

fn default_channel() -> String {
    "".to_string()
}

fn default_resource_type() -> String {
    "".to_string()
}

fn default_resource_id() -> String {
    "".to_string()
}

fn default_parent_resource_type() -> String {
    "".to_string()
}

fn default_parent_resource_id() -> String {
    "".to_string()
}

fn default_team_id() -> String {
    "".to_string()
}

fn default_subject_type() -> String {
    "".to_string()
}

fn default_subject_id() -> String {
    "".to_string()
}

fn default_status() -> String {
    "".to_string()
}

fn default_title() -> String {
    "".to_string()
}

fn default_body() -> String {
    "".to_string()
}

impl Notification {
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

    /// Set message_id
    pub fn set_message_id(mut self, message_id: String) -> Self {
        self.message_id = Some(message_id);
        self
    }

    /// Get message_id
    pub fn message_id(&self) -> Option<&String> {
        self.message_id.as_ref()
    }

    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Get channel
    pub fn channel(&self) -> &String {
        &self.channel
    }

    /// Get resource_type
    pub fn resource_type(&self) -> &String {
        &self.resource_type
    }

    /// Get resource_id
    pub fn resource_id(&self) -> &String {
        &self.resource_id
    }

    /// Get parent_resource_type
    pub fn parent_resource_type(&self) -> &String {
        &self.parent_resource_type
    }

    /// Get parent_resource_id
    pub fn parent_resource_id(&self) -> &String {
        &self.parent_resource_id
    }

    /// Set project_id
    pub fn set_project_id(mut self, project_id: String) -> Self {
        self.project_id = Some(project_id);
        self
    }

    /// Get project_id
    pub fn project_id(&self) -> Option<&String> {
        self.project_id.as_ref()
    }

    /// Get team_id
    pub fn team_id(&self) -> &String {
        &self.team_id
    }

    /// Get subject_type
    pub fn subject_type(&self) -> &String {
        &self.subject_type
    }

    /// Get subject_id
    pub fn subject_id(&self) -> &String {
        &self.subject_id
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get title
    pub fn title(&self) -> &String {
        &self.title
    }

    /// Get body
    pub fn body(&self) -> &String {
        &self.body
    }

    /// Set read
    pub fn set_read(mut self, read: bool) -> Self {
        self.read = Some(read);
        self
    }

    /// Get read
    pub fn read(&self) -> Option<&bool> {
        self.read.as_ref()
    }

    /// Set first_seen
    pub fn set_first_seen(mut self, first_seen: String) -> Self {
        self.first_seen = Some(first_seen);
        self
    }

    /// Get first_seen
    pub fn first_seen(&self) -> Option<&String> {
        self.first_seen.as_ref()
    }

    /// Set last_seen
    pub fn set_last_seen(mut self, last_seen: String) -> Self {
        self.last_seen = Some(last_seen);
        self
    }

    /// Get last_seen
    pub fn last_seen(&self) -> Option<&String> {
        self.last_seen.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notification_creation() {
        let _model = <Notification as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.r#type();
        let _ = _model.channel();
        let _ = _model.resource_type();
        let _ = _model.resource_id();
        let _ = _model.parent_resource_type();
        let _ = _model.parent_resource_id();
        let _ = _model.team_id();
        let _ = _model.subject_type();
        let _ = _model.subject_id();
        let _ = _model.status();
        let _ = _model.title();
        let _ = _model.body();
    }

    #[test]
    fn test_notification_serialization() {
        let model = <Notification as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Notification, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
