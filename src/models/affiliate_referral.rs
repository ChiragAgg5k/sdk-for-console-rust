//! AffiliateReferral model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// AffiliateReferral
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AffiliateReferral {
    /// Referral ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Referral creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Referral update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Affiliate link ID used for attribution.
    #[serde(rename = "linkId")]
    #[serde(default = "default_link_id")]
    pub link_id: String,
    /// Privacy-safe truncated referred user ID.
    #[serde(rename = "referredUserMaskedId")]
    #[serde(default = "default_referred_user_masked_id")]
    pub referred_user_masked_id: String,
    /// ISO 3166-1 alpha-2 country code of the referred user at signup, when
    /// available.
    #[serde(rename = "referredUserCountry")]
    #[serde(default = "default_referred_user_country")]
    pub referred_user_country: String,
    /// Referral status. Can be one of `pending`, `converted`, or `expired`.
    /// `expired` is derived from `expiresAt` when still pending.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// Attribution time in ISO 8601 format.
    #[serde(rename = "attributedAt")]
    #[serde(default = "default_attributed_at")]
    pub attributed_at: String,
    /// Attribution expiry time in ISO 8601 format.
    #[serde(rename = "expiresAt")]
    #[serde(default = "default_expires_at")]
    pub expires_at: String,
    /// Conversion time in ISO 8601 format.
    #[serde(rename = "convertedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub converted_at: Option<String>,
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

fn default_link_id() -> String {
    "".to_string()
}

fn default_referred_user_masked_id() -> String {
    "".to_string()
}

fn default_referred_user_country() -> String {
    "".to_string()
}

fn default_status() -> String {
    "".to_string()
}

fn default_attributed_at() -> String {
    "".to_string()
}

fn default_expires_at() -> String {
    "".to_string()
}

impl AffiliateReferral {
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

    /// Get link_id
    pub fn link_id(&self) -> &String {
        &self.link_id
    }

    /// Get referred_user_masked_id
    pub fn referred_user_masked_id(&self) -> &String {
        &self.referred_user_masked_id
    }

    /// Get referred_user_country
    pub fn referred_user_country(&self) -> &String {
        &self.referred_user_country
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get attributed_at
    pub fn attributed_at(&self) -> &String {
        &self.attributed_at
    }

    /// Get expires_at
    pub fn expires_at(&self) -> &String {
        &self.expires_at
    }

    /// Set converted_at
    pub fn set_converted_at(mut self, converted_at: String) -> Self {
        self.converted_at = Some(converted_at);
        self
    }

    /// Get converted_at
    pub fn converted_at(&self) -> Option<&String> {
        self.converted_at.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_affiliate_referral_creation() {
        let _model = <AffiliateReferral as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.link_id();
        let _ = _model.referred_user_masked_id();
        let _ = _model.referred_user_country();
        let _ = _model.status();
        let _ = _model.attributed_at();
        let _ = _model.expires_at();
    }

    #[test]
    fn test_affiliate_referral_serialization() {
        let model = <AffiliateReferral as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AffiliateReferral, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
