//! UsageUsers model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// UsageUsers
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsageUsers {
    /// Time range of the usage stats.
    #[serde(rename = "range")]
    #[serde(default = "default_range")]
    pub range: String,
    /// Total aggregated number of statistics of users.
    #[serde(rename = "usersTotal")]
    #[serde(default = "default_users_total")]
    pub users_total: i64,
    /// Total aggregated number of active sessions.
    #[serde(rename = "sessionsTotal")]
    #[serde(default = "default_sessions_total")]
    pub sessions_total: i64,
    /// Aggregated number of users per period.
    #[serde(rename = "users")]
    #[serde(default = "default_users")]
    pub users: Vec<crate::models::Metric>,
    /// Aggregated number of active sessions  per period.
    #[serde(rename = "sessions")]
    #[serde(default = "default_sessions")]
    pub sessions: Vec<crate::models::Metric>,
}

fn default_range() -> String {
    "".to_string()
}

fn default_users_total() -> i64 {
    0
}

fn default_sessions_total() -> i64 {
    0
}

fn default_users() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_sessions() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl UsageUsers {
    /// Get range
    pub fn range(&self) -> &String {
        &self.range
    }

    /// Get users_total
    pub fn users_total(&self) -> &i64 {
        &self.users_total
    }

    /// Get sessions_total
    pub fn sessions_total(&self) -> &i64 {
        &self.sessions_total
    }

    /// Get users
    pub fn users(&self) -> &Vec<crate::models::Metric> {
        &self.users
    }

    /// Get sessions
    pub fn sessions(&self) -> &Vec<crate::models::Metric> {
        &self.sessions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_users_creation() {
        let _model = <UsageUsers as Default>::default();
        let _ = _model.range();
        let _ = _model.users_total();
        let _ = _model.sessions_total();
        let _ = _model.users();
        let _ = _model.sessions();
    }

    #[test]
    fn test_usage_users_serialization() {
        let model = <UsageUsers as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsageUsers, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
