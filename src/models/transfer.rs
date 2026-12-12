//! Transfer model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Transfer
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Transfer {
    /// Transfer ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Transfer creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Transfer update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Type of the resource being transferred.
    #[serde(rename = "resourceType")]
    #[serde(default = "default_resource_type")]
    pub resource_type: String,
    /// ID of the resource being transferred.
    #[serde(rename = "resourceId")]
    #[serde(default = "default_resource_id")]
    pub resource_id: String,
    /// Name of the resource being transferred, so the recipient can see what they
    /// are claiming.
    #[serde(rename = "resourceName")]
    #[serde(default = "default_resource_name")]
    pub resource_name: String,
    /// Type of the sender that owns the resource.
    #[serde(rename = "senderType")]
    #[serde(default = "default_sender_type")]
    pub sender_type: String,
    /// ID of the sender that owns the resource.
    #[serde(rename = "senderId")]
    #[serde(default = "default_sender_id")]
    pub sender_id: String,
    /// Name of the sender that owns the resource.
    #[serde(rename = "senderName")]
    #[serde(default = "default_sender_name")]
    pub sender_name: String,
    /// Type of the recipient that can claim the resource.
    #[serde(rename = "recipientType")]
    #[serde(default = "default_recipient_type")]
    pub recipient_type: String,
    /// ID of the only recipient that can claim the resource. Empty when any
    /// recipient of the recipient type can claim it.
    #[serde(rename = "recipientId")]
    #[serde(default = "default_recipient_id")]
    pub recipient_id: String,
    /// Name of the only recipient that can claim the resource. Empty when any
    /// recipient of the recipient type can claim it.
    #[serde(rename = "recipientName")]
    #[serde(default = "default_recipient_name")]
    pub recipient_name: String,
    /// Transfer status. Possible values: pending, accepted. An accepted transfer
    /// can't be claimed again.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// Transfer expiration date in ISO 8601 format.
    #[serde(rename = "expire")]
    #[serde(default = "default_expire")]
    pub expire: String,
    /// Secret the recipient uses to claim the resource. Only returned to the
    /// sender.
    #[serde(rename = "secret")]
    #[serde(default = "default_secret")]
    pub secret: String,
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

fn default_resource_type() -> String {
    "".to_string()
}

fn default_resource_id() -> String {
    "".to_string()
}

fn default_resource_name() -> String {
    "".to_string()
}

fn default_sender_type() -> String {
    "".to_string()
}

fn default_sender_id() -> String {
    "".to_string()
}

fn default_sender_name() -> String {
    "".to_string()
}

fn default_recipient_type() -> String {
    "".to_string()
}

fn default_recipient_id() -> String {
    "".to_string()
}

fn default_recipient_name() -> String {
    "".to_string()
}

fn default_status() -> String {
    "".to_string()
}

fn default_expire() -> String {
    "".to_string()
}

fn default_secret() -> String {
    "".to_string()
}

impl Transfer {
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

    /// Get resource_type
    pub fn resource_type(&self) -> &String {
        &self.resource_type
    }

    /// Get resource_id
    pub fn resource_id(&self) -> &String {
        &self.resource_id
    }

    /// Get resource_name
    pub fn resource_name(&self) -> &String {
        &self.resource_name
    }

    /// Get sender_type
    pub fn sender_type(&self) -> &String {
        &self.sender_type
    }

    /// Get sender_id
    pub fn sender_id(&self) -> &String {
        &self.sender_id
    }

    /// Get sender_name
    pub fn sender_name(&self) -> &String {
        &self.sender_name
    }

    /// Get recipient_type
    pub fn recipient_type(&self) -> &String {
        &self.recipient_type
    }

    /// Get recipient_id
    pub fn recipient_id(&self) -> &String {
        &self.recipient_id
    }

    /// Get recipient_name
    pub fn recipient_name(&self) -> &String {
        &self.recipient_name
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get expire
    pub fn expire(&self) -> &String {
        &self.expire
    }

    /// Get secret
    pub fn secret(&self) -> &String {
        &self.secret
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transfer_creation() {
        let _model = <Transfer as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.resource_type();
        let _ = _model.resource_id();
        let _ = _model.resource_name();
        let _ = _model.sender_type();
        let _ = _model.sender_id();
        let _ = _model.sender_name();
        let _ = _model.recipient_type();
        let _ = _model.recipient_id();
        let _ = _model.recipient_name();
        let _ = _model.status();
        let _ = _model.expire();
        let _ = _model.secret();
    }

    #[test]
    fn test_transfer_serialization() {
        let model = <Transfer as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Transfer, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
