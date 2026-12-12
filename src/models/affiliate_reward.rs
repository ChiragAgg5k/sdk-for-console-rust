//! AffiliateReward model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// AffiliateReward
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AffiliateReward {
    /// Reward ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Reward creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Reward update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// User ID of the reward owner.
    #[serde(rename = "userId")]
    #[serde(default = "default_user_id")]
    pub user_id: String,
    /// Affiliate link ID that earned this reward.
    #[serde(rename = "linkId")]
    #[serde(default = "default_link_id")]
    pub link_id: String,
    /// Referral ID that earned this reward.
    #[serde(rename = "referralId")]
    #[serde(default = "default_referral_id")]
    pub referral_id: String,
    /// Reward amount in USD.
    #[serde(rename = "amount")]
    #[serde(default = "default_amount")]
    pub amount: f64,
    /// Reward status. Can be one of `pending` or `claimed`.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// Organization ID the reward was claimed on.
    #[serde(rename = "teamId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<String>,
    /// Credit document ID created when the reward was claimed.
    #[serde(rename = "creditId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credit_id: Option<String>,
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

fn default_link_id() -> String {
    "".to_string()
}

fn default_referral_id() -> String {
    "".to_string()
}

fn default_amount() -> f64 {
    0.0
}

fn default_status() -> String {
    "".to_string()
}

impl AffiliateReward {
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

    /// Get link_id
    pub fn link_id(&self) -> &String {
        &self.link_id
    }

    /// Get referral_id
    pub fn referral_id(&self) -> &String {
        &self.referral_id
    }

    /// Get amount
    pub fn amount(&self) -> &f64 {
        &self.amount
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Set team_id
    pub fn set_team_id(mut self, team_id: String) -> Self {
        self.team_id = Some(team_id);
        self
    }

    /// Get team_id
    pub fn team_id(&self) -> Option<&String> {
        self.team_id.as_ref()
    }

    /// Set credit_id
    pub fn set_credit_id(mut self, credit_id: String) -> Self {
        self.credit_id = Some(credit_id);
        self
    }

    /// Get credit_id
    pub fn credit_id(&self) -> Option<&String> {
        self.credit_id.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_affiliate_reward_creation() {
        let _model = <AffiliateReward as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.user_id();
        let _ = _model.link_id();
        let _ = _model.referral_id();
        let _ = _model.amount();
        let _ = _model.status();
    }

    #[test]
    fn test_affiliate_reward_serialization() {
        let model = <AffiliateReward as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AffiliateReward, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
