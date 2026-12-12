//! AffiliateLink model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// AffiliateLink
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AffiliateLink {
    /// Link ID. This is the shareable referral code.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Link creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Link update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// User ID of the link owner.
    #[serde(rename = "userId")]
    #[serde(default = "default_user_id")]
    pub user_id: String,
    /// Optional link name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Link status. Can be one of `active` or `disabled`.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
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

fn default_user_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_status() -> String {
    "".to_string()
}

impl AffiliateLink {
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

    /// Get user_id
    pub fn user_id(&self) -> &String {
        &self.user_id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_affiliate_link_creation() {
        let _model = <AffiliateLink as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.user_id();
        let _ = _model.name();
        let _ = _model.status();
    }

    #[test]
    fn test_affiliate_link_serialization() {
        let model = <AffiliateLink as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AffiliateLink, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
