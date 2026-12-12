//! OrganizationList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Organizations list
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct OrganizationList {
    /// Total number of teams that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of teams.
    #[serde(rename = "teams")]
    #[serde(default = "default_teams")]
    pub teams: Vec<crate::models::Organization>,
}

fn default_total() -> i64 {
    0
}

fn default_teams() -> Vec<crate::models::Organization> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl OrganizationList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get teams
    pub fn teams(&self) -> &Vec<crate::models::Organization> {
        &self.teams
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_organization_list_creation() {
        let _model = <OrganizationList as Default>::default();
        let _ = _model.total();
        let _ = _model.teams();
    }

    #[test]
    fn test_organization_list_serialization() {
        let model = <OrganizationList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<OrganizationList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
