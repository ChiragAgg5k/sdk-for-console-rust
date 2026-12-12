//! AffiliateReferralList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Affiliate referrals list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AffiliateReferralList {
    /// Total number of referrals that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of referrals.
    #[serde(rename = "referrals")]
    #[serde(default = "default_referrals")]
    pub referrals: Vec<crate::models::AffiliateReferral>,
}

fn default_total() -> i64 {
    0
}

fn default_referrals() -> Vec<crate::models::AffiliateReferral> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl AffiliateReferralList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get referrals
    pub fn referrals(&self) -> &Vec<crate::models::AffiliateReferral> {
        &self.referrals
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_affiliate_referral_list_creation() {
        let _model = <AffiliateReferralList as Default>::default();
        let _ = _model.total();
        let _ = _model.referrals();
    }

    #[test]
    fn test_affiliate_referral_list_serialization() {
        let model = <AffiliateReferralList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AffiliateReferralList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
