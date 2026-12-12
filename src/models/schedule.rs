//! Schedule model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Schedule
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Schedule {
    /// Schedule ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Schedule creation date in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Schedule update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// The resource type associated with this schedule.
    #[serde(rename = "resourceType")]
    #[serde(default = "default_resource_type")]
    pub resource_type: String,
    /// The resource ID associated with this schedule.
    #[serde(rename = "resourceId")]
    #[serde(default = "default_resource_id")]
    pub resource_id: String,
    /// Change-tracking timestamp used by the scheduler to detect resource changes
    /// in ISO 8601 format.
    #[serde(rename = "resourceUpdatedAt")]
    #[serde(default = "default_resource_updated_at")]
    pub resource_updated_at: String,
    /// The project ID associated with this schedule.
    #[serde(rename = "projectId")]
    #[serde(default = "default_project_id")]
    pub project_id: String,
    /// The CRON schedule expression.
    #[serde(rename = "schedule")]
    #[serde(default = "default_schedule")]
    pub schedule: String,
    /// Minutes between runs. 0 when the schedule has no interval.
    #[serde(rename = "interval")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<i64>,
    /// Schedule data used to store resource-specific context needed for execution.
    #[serde(rename = "data")]
    #[serde(default = "default_data")]
    pub data: serde_json::Value,
    /// Whether the schedule is active.
    #[serde(rename = "active")]
    #[serde(default = "default_active")]
    pub active: bool,
    /// The region where the schedule is deployed.
    #[serde(rename = "region")]
    #[serde(default = "default_region")]
    pub region: String,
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

fn default_resource_type() -> String {
    "".to_string()
}

fn default_resource_id() -> String {
    "".to_string()
}

fn default_resource_updated_at() -> String {
    "".to_string()
}

fn default_project_id() -> String {
    "".to_string()
}

fn default_schedule() -> String {
    "".to_string()
}

fn default_data() -> serde_json::Value {
    serde_json::json!({})
}

fn default_active() -> bool {
    false
}

fn default_region() -> String {
    "".to_string()
}

impl Schedule {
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

    /// Get resource_type
    pub fn resource_type(&self) -> &String {
        &self.resource_type
    }

    /// Get resource_id
    pub fn resource_id(&self) -> &String {
        &self.resource_id
    }

    /// Get resource_updated_at
    pub fn resource_updated_at(&self) -> &String {
        &self.resource_updated_at
    }

    /// Get project_id
    pub fn project_id(&self) -> &String {
        &self.project_id
    }

    /// Get schedule
    pub fn schedule(&self) -> &String {
        &self.schedule
    }

    /// Set interval
    pub fn set_interval(mut self, interval: i64) -> Self {
        self.interval = Some(interval);
        self
    }

    /// Get interval
    pub fn interval(&self) -> Option<&i64> {
        self.interval.as_ref()
    }

    /// Get data
    pub fn data(&self) -> &serde_json::Value {
        &self.data
    }

    /// Get active
    pub fn active(&self) -> &bool {
        &self.active
    }

    /// Get region
    pub fn region(&self) -> &String {
        &self.region
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schedule_creation() {
        let _model = <Schedule as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.resource_type();
        let _ = _model.resource_id();
        let _ = _model.resource_updated_at();
        let _ = _model.project_id();
        let _ = _model.schedule();
        let _ = _model.data();
        let _ = _model.active();
        let _ = _model.region();
    }

    #[test]
    fn test_schedule_serialization() {
        let model = <Schedule as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Schedule, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
