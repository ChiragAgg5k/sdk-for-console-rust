//! Credit model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Credit
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Credit {
    /// Credit ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Credit creation time in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Credit update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Credit permissions. [Learn more about permissions](/docs/permissions).
    #[serde(rename = "$permissions")]
    #[serde(default = "default_permissions")]
    pub permissions: Vec<String>,
    /// coupon ID
    #[serde(rename = "couponId")]
    #[serde(default = "default_coupon_id")]
    pub coupon_id: String,
    /// ID of the User.
    #[serde(rename = "userId")]
    #[serde(default = "default_user_id")]
    pub user_id: String,
    /// ID of the Team.
    #[serde(rename = "teamId")]
    #[serde(default = "default_team_id")]
    pub team_id: String,
    /// Provided credit amount
    #[serde(rename = "credits")]
    #[serde(default = "default_credits")]
    pub credits: f64,
    /// Provided credit amount
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: f64,
    /// Credit expiration time in ISO 8601 format.
    #[serde(rename = "expiration")]
    #[serde(default = "default_expiration")]
    pub expiration: String,
    /// Status of the credit. Can be one of `disabled`, `active` or `expired`.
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

fn default_permissions() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_coupon_id() -> String {
    "".to_string()
}

fn default_user_id() -> String {
    "".to_string()
}

fn default_team_id() -> String {
    "".to_string()
}

fn default_credits() -> f64 {
    0.0
}

fn default_total() -> f64 {
    0.0
}

fn default_expiration() -> String {
    "".to_string()
}

fn default_status() -> String {
    "".to_string()
}

impl Credit {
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

    /// Get permissions
    pub fn permissions(&self) -> &Vec<String> {
        &self.permissions
    }

    /// Get coupon_id
    pub fn coupon_id(&self) -> &String {
        &self.coupon_id
    }

    /// Get user_id
    pub fn user_id(&self) -> &String {
        &self.user_id
    }

    /// Get team_id
    pub fn team_id(&self) -> &String {
        &self.team_id
    }

    /// Get credits
    pub fn credits(&self) -> &f64 {
        &self.credits
    }

    /// Get total
    pub fn total(&self) -> &f64 {
        &self.total
    }

    /// Get expiration
    pub fn expiration(&self) -> &String {
        &self.expiration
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
    fn test_credit_creation() {
        let _model = <Credit as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.permissions();
        let _ = _model.coupon_id();
        let _ = _model.user_id();
        let _ = _model.team_id();
        let _ = _model.credits();
        let _ = _model.total();
        let _ = _model.expiration();
        let _ = _model.status();
    }

    #[test]
    fn test_credit_serialization() {
        let model = <Credit as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Credit, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
