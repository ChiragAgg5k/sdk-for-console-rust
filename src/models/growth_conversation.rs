//! GrowthConversation model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Growth Conversation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct GrowthConversation {
    /// Conversation type.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
    /// Email address the conversation was filed under. For a signed in console
    /// user this is the account email.
    #[serde(rename = "email")]
    #[serde(default = "default_email")]
    pub email: String,
    /// Organization ID the conversation was filed against. Empty when none was
    /// given or the user is not a member.
    #[serde(rename = "organizationId")]
    #[serde(default = "default_organization_id")]
    pub organization_id: String,
}

fn default_type() -> String {
    "".to_string()
}

fn default_email() -> String {
    "".to_string()
}

fn default_organization_id() -> String {
    "".to_string()
}

impl GrowthConversation {
    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }

    /// Get email
    pub fn email(&self) -> &String {
        &self.email
    }

    /// Get organization_id
    pub fn organization_id(&self) -> &String {
        &self.organization_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_growth_conversation_creation() {
        let _model = <GrowthConversation as Default>::default();
        let _ = _model.r#type();
        let _ = _model.email();
        let _ = _model.organization_id();
    }

    #[test]
    fn test_growth_conversation_serialization() {
        let model = <GrowthConversation as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<GrowthConversation, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
