//! AffiliateRewardList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Affiliate rewards list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AffiliateRewardList {
    /// Total number of rewards that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of rewards.
    #[serde(rename = "rewards")]
    #[serde(default = "default_rewards")]
    pub rewards: Vec<crate::models::AffiliateReward>,
}

fn default_total() -> i64 {
    0
}

fn default_rewards() -> Vec<crate::models::AffiliateReward> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl AffiliateRewardList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get rewards
    pub fn rewards(&self) -> &Vec<crate::models::AffiliateReward> {
        &self.rewards
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_affiliate_reward_list_creation() {
        let _model = <AffiliateRewardList as Default>::default();
        let _ = _model.total();
        let _ = _model.rewards();
    }

    #[test]
    fn test_affiliate_reward_list_serialization() {
        let model = <AffiliateRewardList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AffiliateRewardList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
