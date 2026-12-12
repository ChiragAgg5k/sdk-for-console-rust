//! AggregationTeam model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Team
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct AggregationTeam {
    /// Aggregation ID.
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Aggregation creation time in ISO 8601 format.
    #[serde(rename = "$createdAt")]
    #[serde(default = "default_created_at")]
    pub created_at: String,
    /// Aggregation update date in ISO 8601 format.
    #[serde(rename = "$updatedAt")]
    #[serde(default = "default_updated_at")]
    pub updated_at: String,
    /// Aggregation permissions. [Learn more about permissions](/docs/permissions).
    #[serde(rename = "$permissions")]
    #[serde(default = "default_permissions")]
    pub permissions: Vec<String>,
    /// Beginning date of the invoice
    #[serde(rename = "from")]
    #[serde(default = "default_from")]
    pub from: String,
    /// End date of the invoice
    #[serde(rename = "to")]
    #[serde(default = "default_to")]
    pub to: String,
    /// Total storage usage
    #[serde(rename = "usageStorage")]
    #[serde(default = "default_usage_storage")]
    pub usage_storage: i64,
    /// Total storage usage with builds storage
    #[serde(rename = "usageTotalStorage")]
    #[serde(default = "default_usage_total_storage")]
    pub usage_total_storage: i64,
    /// Total files storage usage
    #[serde(rename = "usageFilesStorage")]
    #[serde(default = "default_usage_files_storage")]
    pub usage_files_storage: i64,
    /// Total deployments storage usage
    #[serde(rename = "usageDeploymentsStorage")]
    #[serde(default = "default_usage_deployments_storage")]
    pub usage_deployments_storage: i64,
    /// Total builds storage usage
    #[serde(rename = "usageBuildsStorage")]
    #[serde(default = "default_usage_builds_storage")]
    pub usage_builds_storage: i64,
    /// Total databases storage usage
    #[serde(rename = "usageDatabasesStorage")]
    #[serde(default = "default_usage_databases_storage")]
    pub usage_databases_storage: i64,
    /// Total functions storage usage, deployments and builds together. Supersedes
    /// usageDeploymentsStorage and usageBuildsStorage.
    #[serde(rename = "usageFunctionsStorage")]
    #[serde(default = "default_usage_functions_storage")]
    pub usage_functions_storage: i64,
    /// Total sites storage usage, deployments and builds together. Supersedes
    /// usageDeploymentsStorage and usageBuildsStorage.
    #[serde(rename = "usageSitesStorage")]
    #[serde(default = "default_usage_sites_storage")]
    pub usage_sites_storage: i64,
    /// Total videos storage usage from packaged renditions, captions, and
    /// timelines.
    #[serde(rename = "usageVideosStorage")]
    #[serde(default = "default_usage_videos_storage")]
    pub usage_videos_storage: i64,
    /// Total active users for the billing period
    #[serde(rename = "usageUsers")]
    #[serde(default = "default_usage_users")]
    pub usage_users: i64,
    /// Total number of executions for the billing period
    #[serde(rename = "usageExecutions")]
    #[serde(default = "default_usage_executions")]
    pub usage_executions: i64,
    /// Total bandwidth usage for the billing period
    #[serde(rename = "usageBandwidth")]
    #[serde(default = "default_usage_bandwidth")]
    pub usage_bandwidth: i64,
    /// Peak concurrent realtime connections for the billing period
    #[serde(rename = "usageRealtime")]
    #[serde(default = "default_usage_realtime")]
    pub usage_realtime: i64,
    /// Total realtime messages sent for the billing period
    #[serde(rename = "usageRealtimeMessages")]
    #[serde(default = "default_usage_realtime_messages")]
    pub usage_realtime_messages: i64,
    /// Total realtime bandwidth usage for the billing period
    #[serde(rename = "usageRealtimeBandwidth")]
    #[serde(default = "default_usage_realtime_bandwidth")]
    pub usage_realtime_bandwidth: i64,
    /// Additional members
    #[serde(rename = "additionalMembers")]
    #[serde(default = "default_additional_members")]
    pub additional_members: i64,
    /// Additional members cost
    #[serde(rename = "additionalMemberAmount")]
    #[serde(default = "default_additional_member_amount")]
    pub additional_member_amount: i64,
    /// Additional storage usage cost
    #[serde(rename = "additionalStorageAmount")]
    #[serde(default = "default_additional_storage_amount")]
    pub additional_storage_amount: i64,
    /// Additional users usage cost.
    #[serde(rename = "additionalUsersAmount")]
    #[serde(default = "default_additional_users_amount")]
    pub additional_users_amount: i64,
    /// Additional executions usage cost
    #[serde(rename = "additionalExecutionsAmount")]
    #[serde(default = "default_additional_executions_amount")]
    pub additional_executions_amount: i64,
    /// Additional bandwidth usage cost
    #[serde(rename = "additionalBandwidthAmount")]
    #[serde(default = "default_additional_bandwidth_amount")]
    pub additional_bandwidth_amount: i64,
    /// Additional realtime usage cost
    #[serde(rename = "additionalRealtimeAmount")]
    #[serde(default = "default_additional_realtime_amount")]
    pub additional_realtime_amount: i64,
    /// Billing plan
    #[serde(rename = "plan")]
    #[serde(default = "default_plan")]
    pub plan: String,
    /// Aggregated amount
    #[serde(rename = "amount")]
    #[serde(default = "default_amount")]
    pub amount: i64,
    /// Aggregation project breakdown
    #[serde(rename = "breakdown")]
    #[serde(default = "default_breakdown")]
    pub breakdown: Vec<crate::models::AggregationBreakdown>,
    /// Usage resources
    #[serde(rename = "resources")]
    #[serde(default = "default_resources")]
    pub resources: Vec<crate::models::UsageResources>,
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

fn default_from() -> String {
    "".to_string()
}

fn default_to() -> String {
    "".to_string()
}

fn default_usage_storage() -> i64 {
    0
}

fn default_usage_total_storage() -> i64 {
    0
}

fn default_usage_files_storage() -> i64 {
    0
}

fn default_usage_deployments_storage() -> i64 {
    0
}

fn default_usage_builds_storage() -> i64 {
    0
}

fn default_usage_databases_storage() -> i64 {
    0
}

fn default_usage_functions_storage() -> i64 {
    0
}

fn default_usage_sites_storage() -> i64 {
    0
}

fn default_usage_videos_storage() -> i64 {
    0
}

fn default_usage_users() -> i64 {
    0
}

fn default_usage_executions() -> i64 {
    0
}

fn default_usage_bandwidth() -> i64 {
    0
}

fn default_usage_realtime() -> i64 {
    0
}

fn default_usage_realtime_messages() -> i64 {
    0
}

fn default_usage_realtime_bandwidth() -> i64 {
    0
}

fn default_additional_members() -> i64 {
    0
}

fn default_additional_member_amount() -> i64 {
    0
}

fn default_additional_storage_amount() -> i64 {
    0
}

fn default_additional_users_amount() -> i64 {
    0
}

fn default_additional_executions_amount() -> i64 {
    0
}

fn default_additional_bandwidth_amount() -> i64 {
    0
}

fn default_additional_realtime_amount() -> i64 {
    0
}

fn default_plan() -> String {
    "".to_string()
}

fn default_amount() -> i64 {
    0
}

fn default_breakdown() -> Vec<crate::models::AggregationBreakdown> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_resources() -> Vec<crate::models::UsageResources> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl AggregationTeam {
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

    /// Get from
    pub fn from(&self) -> &String {
        &self.from
    }

    /// Get to
    pub fn to(&self) -> &String {
        &self.to
    }

    /// Get usage_storage
    pub fn usage_storage(&self) -> &i64 {
        &self.usage_storage
    }

    /// Get usage_total_storage
    pub fn usage_total_storage(&self) -> &i64 {
        &self.usage_total_storage
    }

    /// Get usage_files_storage
    pub fn usage_files_storage(&self) -> &i64 {
        &self.usage_files_storage
    }

    /// Get usage_deployments_storage
    pub fn usage_deployments_storage(&self) -> &i64 {
        &self.usage_deployments_storage
    }

    /// Get usage_builds_storage
    pub fn usage_builds_storage(&self) -> &i64 {
        &self.usage_builds_storage
    }

    /// Get usage_databases_storage
    pub fn usage_databases_storage(&self) -> &i64 {
        &self.usage_databases_storage
    }

    /// Get usage_functions_storage
    pub fn usage_functions_storage(&self) -> &i64 {
        &self.usage_functions_storage
    }

    /// Get usage_sites_storage
    pub fn usage_sites_storage(&self) -> &i64 {
        &self.usage_sites_storage
    }

    /// Get usage_videos_storage
    pub fn usage_videos_storage(&self) -> &i64 {
        &self.usage_videos_storage
    }

    /// Get usage_users
    pub fn usage_users(&self) -> &i64 {
        &self.usage_users
    }

    /// Get usage_executions
    pub fn usage_executions(&self) -> &i64 {
        &self.usage_executions
    }

    /// Get usage_bandwidth
    pub fn usage_bandwidth(&self) -> &i64 {
        &self.usage_bandwidth
    }

    /// Get usage_realtime
    pub fn usage_realtime(&self) -> &i64 {
        &self.usage_realtime
    }

    /// Get usage_realtime_messages
    pub fn usage_realtime_messages(&self) -> &i64 {
        &self.usage_realtime_messages
    }

    /// Get usage_realtime_bandwidth
    pub fn usage_realtime_bandwidth(&self) -> &i64 {
        &self.usage_realtime_bandwidth
    }

    /// Get additional_members
    pub fn additional_members(&self) -> &i64 {
        &self.additional_members
    }

    /// Get additional_member_amount
    pub fn additional_member_amount(&self) -> &i64 {
        &self.additional_member_amount
    }

    /// Get additional_storage_amount
    pub fn additional_storage_amount(&self) -> &i64 {
        &self.additional_storage_amount
    }

    /// Get additional_users_amount
    pub fn additional_users_amount(&self) -> &i64 {
        &self.additional_users_amount
    }

    /// Get additional_executions_amount
    pub fn additional_executions_amount(&self) -> &i64 {
        &self.additional_executions_amount
    }

    /// Get additional_bandwidth_amount
    pub fn additional_bandwidth_amount(&self) -> &i64 {
        &self.additional_bandwidth_amount
    }

    /// Get additional_realtime_amount
    pub fn additional_realtime_amount(&self) -> &i64 {
        &self.additional_realtime_amount
    }

    /// Get plan
    pub fn plan(&self) -> &String {
        &self.plan
    }

    /// Get amount
    pub fn amount(&self) -> &i64 {
        &self.amount
    }

    /// Get breakdown
    pub fn breakdown(&self) -> &Vec<crate::models::AggregationBreakdown> {
        &self.breakdown
    }

    /// Get resources
    pub fn resources(&self) -> &Vec<crate::models::UsageResources> {
        &self.resources
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aggregation_team_creation() {
        let _model = <AggregationTeam as Default>::default();
        let _ = _model.id();
        let _ = _model.created_at();
        let _ = _model.updated_at();
        let _ = _model.permissions();
        let _ = _model.from();
        let _ = _model.to();
        let _ = _model.usage_storage();
        let _ = _model.usage_total_storage();
        let _ = _model.usage_files_storage();
        let _ = _model.usage_deployments_storage();
        let _ = _model.usage_builds_storage();
        let _ = _model.usage_databases_storage();
        let _ = _model.usage_functions_storage();
        let _ = _model.usage_sites_storage();
        let _ = _model.usage_videos_storage();
        let _ = _model.usage_users();
        let _ = _model.usage_executions();
        let _ = _model.usage_bandwidth();
        let _ = _model.usage_realtime();
        let _ = _model.usage_realtime_messages();
        let _ = _model.usage_realtime_bandwidth();
        let _ = _model.additional_members();
        let _ = _model.additional_member_amount();
        let _ = _model.additional_storage_amount();
        let _ = _model.additional_users_amount();
        let _ = _model.additional_executions_amount();
        let _ = _model.additional_bandwidth_amount();
        let _ = _model.additional_realtime_amount();
        let _ = _model.plan();
        let _ = _model.amount();
        let _ = _model.breakdown();
        let _ = _model.resources();
    }

    #[test]
    fn test_aggregation_team_serialization() {
        let model = <AggregationTeam as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<AggregationTeam, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
