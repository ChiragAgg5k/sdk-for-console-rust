//! Coupon model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Coupon
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Coupon {
    /// coupon ID
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// coupon ID
    #[serde(rename = "code")]
    #[serde(default = "default_code")]
    pub code: String,
    /// Provided credit amount
    #[serde(rename = "credits")]
    #[serde(default = "default_credits")]
    pub credits: f64,
    /// Coupon expiration time in ISO 8601 format.
    #[serde(rename = "expiration")]
    #[serde(default = "default_expiration")]
    pub expiration: String,
    /// Credit validity in days.
    #[serde(rename = "validity")]
    pub validity: i64,
    /// Campaign the coupon is associated with`.
    #[serde(rename = "campaign")]
    #[serde(default = "default_campaign")]
    pub campaign: String,
    /// Status of the coupon. Can be one of `disabled`, `active` or `expired`.
    #[serde(rename = "status")]
    #[serde(default = "default_status")]
    pub status: String,
    /// If the coupon is only valid for new organizations or not.
    #[serde(rename = "onlyNewOrgs")]
    #[serde(default = "default_only_new_orgs")]
    pub only_new_orgs: bool,
}

fn default_id() -> String {
    "".to_string()
}

fn default_code() -> String {
    "".to_string()
}

fn default_credits() -> f64 {
    0.0
}

fn default_expiration() -> String {
    "".to_string()
}

fn default_campaign() -> String {
    "".to_string()
}

fn default_status() -> String {
    "".to_string()
}

fn default_only_new_orgs() -> bool {
    false
}

impl Coupon {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get code
    pub fn code(&self) -> &String {
        &self.code
    }

    /// Get credits
    pub fn credits(&self) -> &f64 {
        &self.credits
    }

    /// Get expiration
    pub fn expiration(&self) -> &String {
        &self.expiration
    }

    /// Get validity
    pub fn validity(&self) -> &i64 {
        &self.validity
    }

    /// Get campaign
    pub fn campaign(&self) -> &String {
        &self.campaign
    }

    /// Get status
    pub fn status(&self) -> &String {
        &self.status
    }

    /// Get only_new_orgs
    pub fn only_new_orgs(&self) -> &bool {
        &self.only_new_orgs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coupon_creation() {
        let _model = <Coupon as Default>::default();
        let _ = _model.id();
        let _ = _model.code();
        let _ = _model.credits();
        let _ = _model.expiration();
        let _ = _model.validity();
        let _ = _model.campaign();
        let _ = _model.status();
        let _ = _model.only_new_orgs();
    }

    #[test]
    fn test_coupon_serialization() {
        let model = <Coupon as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Coupon, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
