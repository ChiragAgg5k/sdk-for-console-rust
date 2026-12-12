//! ScheduleList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Schedules List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ScheduleList {
    /// Total number of schedules that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of schedules.
    #[serde(rename = "schedules")]
    #[serde(default = "default_schedules")]
    pub schedules: Vec<crate::models::Schedule>,
}

fn default_total() -> i64 {
    0
}

fn default_schedules() -> Vec<crate::models::Schedule> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl ScheduleList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get schedules
    pub fn schedules(&self) -> &Vec<crate::models::Schedule> {
        &self.schedules
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schedule_list_creation() {
        let _model = <ScheduleList as Default>::default();
        let _ = _model.total();
        let _ = _model.schedules();
    }

    #[test]
    fn test_schedule_list_serialization() {
        let model = <ScheduleList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ScheduleList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
