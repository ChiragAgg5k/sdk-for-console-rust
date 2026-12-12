//! UsagePresence model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// UsagePresence
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsagePresence {
    /// Time range of the usage stats.
    #[serde(rename = "range")]
    #[serde(default = "default_range")]
    pub range: String,
    /// Current total number of online users.
    #[serde(rename = "usersOnlineTotal")]
    #[serde(default = "default_users_online_total")]
    pub users_online_total: i64,
    /// Aggregated number of online users per period.
    #[serde(rename = "presences")]
    #[serde(default = "default_presences")]
    pub presences: Vec<crate::models::Metric>,
}

fn default_range() -> String {
    "".to_string()
}

fn default_users_online_total() -> i64 {
    0
}

fn default_presences() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl UsagePresence {
    /// Get range
    pub fn range(&self) -> &String {
        &self.range
    }

    /// Get users_online_total
    pub fn users_online_total(&self) -> &i64 {
        &self.users_online_total
    }

    /// Get presences
    pub fn presences(&self) -> &Vec<crate::models::Metric> {
        &self.presences
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_presence_creation() {
        let _model = <UsagePresence as Default>::default();
        let _ = _model.range();
        let _ = _model.users_online_total();
        let _ = _model.presences();
    }

    #[test]
    fn test_usage_presence_serialization() {
        let model = <UsagePresence as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsagePresence, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
