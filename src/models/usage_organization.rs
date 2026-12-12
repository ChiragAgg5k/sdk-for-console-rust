//! UsageOrganization model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Organization
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsageOrganization {
    /// Aggregated stats for number of requests.
    #[serde(rename = "bandwidth")]
    #[serde(default = "default_bandwidth")]
    pub bandwidth: Vec<crate::models::Metric>,
    /// Aggregated stats for consumed bandwidth.
    #[serde(rename = "users")]
    #[serde(default = "default_users")]
    pub users: Vec<crate::models::Metric>,
    /// Aggregated stats for function executions.
    #[serde(rename = "executions")]
    #[serde(default = "default_executions")]
    pub executions: Vec<crate::models::Metric>,
    /// Aggregated stats for database reads.
    #[serde(rename = "databasesReads")]
    #[serde(default = "default_databases_reads")]
    pub databases_reads: Vec<crate::models::Metric>,
    /// Aggregated stats for database writes.
    #[serde(rename = "databasesWrites")]
    #[serde(default = "default_databases_writes")]
    pub databases_writes: Vec<crate::models::Metric>,
    /// Code review credits spent across the organization in the period.
    #[serde(rename = "reviewCreditsTotal")]
    #[serde(default = "default_review_credits_total")]
    pub review_credits_total: i64,
    /// Aggregated stats for file transformations.
    #[serde(rename = "imageTransformations")]
    #[serde(default = "default_image_transformations")]
    pub image_transformations: Vec<crate::models::Metric>,
    /// Aggregated stats for total file transformations.
    #[serde(rename = "imageTransformationsTotal")]
    #[serde(default = "default_image_transformations_total")]
    pub image_transformations_total: i64,
    /// Aggregated stats for file transformations.
    #[serde(rename = "screenshotsGenerated")]
    #[serde(default = "default_screenshots_generated")]
    pub screenshots_generated: Vec<crate::models::Metric>,
    /// Aggregated stats for total file transformations.
    #[serde(rename = "screenshotsGeneratedTotal")]
    #[serde(default = "default_screenshots_generated_total")]
    pub screenshots_generated_total: i64,
    /// Aggregated stats for total users.
    #[serde(rename = "usersTotal")]
    #[serde(default = "default_users_total")]
    pub users_total: i64,
    /// Aggregated stats for total executions.
    #[serde(rename = "executionsTotal")]
    #[serde(default = "default_executions_total")]
    pub executions_total: i64,
    /// Aggregated stats for function executions in mb seconds.
    #[serde(rename = "executionsMBSecondsTotal")]
    #[serde(default = "default_executions_mb_seconds_total")]
    pub executions_mb_seconds_total: i64,
    /// Aggregated stats for function builds in mb seconds.
    #[serde(rename = "buildsMBSecondsTotal")]
    #[serde(default = "default_builds_mb_seconds_total")]
    pub builds_mb_seconds_total: i64,
    /// Aggregated stats for total file storage.
    #[serde(rename = "filesStorageTotal")]
    #[serde(default = "default_files_storage_total")]
    pub files_storage_total: i64,
    /// Aggregated stats for total builds storage.
    #[serde(rename = "buildsStorageTotal")]
    #[serde(default = "default_builds_storage_total")]
    pub builds_storage_total: i64,
    /// Aggregated stats for total deployments storage.
    #[serde(rename = "deploymentsStorageTotal")]
    #[serde(default = "default_deployments_storage_total")]
    pub deployments_storage_total: i64,
    /// Aggregated stats for total databases storage.
    #[serde(rename = "databasesStorageTotal")]
    #[serde(default = "default_databases_storage_total")]
    pub databases_storage_total: i64,
    /// Aggregated stats for total databases  reads.
    #[serde(rename = "databasesReadsTotal")]
    #[serde(default = "default_databases_reads_total")]
    pub databases_reads_total: i64,
    /// Aggregated stats for total databases  writes.
    #[serde(rename = "databasesWritesTotal")]
    #[serde(default = "default_databases_writes_total")]
    pub databases_writes_total: i64,
    /// Aggregated stats for total backups storage.
    #[serde(rename = "backupsStorageTotal")]
    #[serde(default = "default_backups_storage_total")]
    pub backups_storage_total: i64,
    /// Aggregated stats for total custom user photos storage.
    #[serde(rename = "avatarsStorageTotal")]
    #[serde(default = "default_avatars_storage_total")]
    pub avatars_storage_total: i64,
    /// Aggregated stats for total videos storage from packaged renditions,
    /// captions, and timelines.
    #[serde(rename = "videosStorageTotal")]
    #[serde(default = "default_videos_storage_total")]
    pub videos_storage_total: i64,
    /// Aggregated stats for total storage.
    #[serde(rename = "storageTotal")]
    #[serde(default = "default_storage_total")]
    pub storage_total: i64,
    /// Aggregated stats for total auth phone.
    #[serde(rename = "authPhoneTotal")]
    #[serde(default = "default_auth_phone_total")]
    pub auth_phone_total: i64,
    /// Aggregated stats for total auth phone estimation.
    #[serde(rename = "authPhoneEstimate")]
    #[serde(default = "default_auth_phone_estimate")]
    pub auth_phone_estimate: i64,
    /// Aggregated stats for each projects.
    #[serde(rename = "projects")]
    #[serde(default = "default_projects")]
    pub projects: Vec<crate::models::UsageOrganizationProject>,
    /// Aggregated stats for realtime connections.
    #[serde(rename = "realtimeConnections")]
    #[serde(default = "default_realtime_connections")]
    pub realtime_connections: Vec<crate::models::Metric>,
    /// Aggregated stats for total realtime connections.
    #[serde(rename = "realtimeConnectionsTotal")]
    #[serde(default = "default_realtime_connections_total")]
    pub realtime_connections_total: i64,
    /// Aggregated stats for realtime messages.
    #[serde(rename = "realtimeMessages")]
    #[serde(default = "default_realtime_messages")]
    pub realtime_messages: Vec<crate::models::Metric>,
    /// Aggregated stats for total realtime messages.
    #[serde(rename = "realtimeMessagesTotal")]
    #[serde(default = "default_realtime_messages_total")]
    pub realtime_messages_total: i64,
    /// Aggregated stats for realtime bandwidth.
    #[serde(rename = "realtimeBandwidth")]
    #[serde(default = "default_realtime_bandwidth")]
    pub realtime_bandwidth: Vec<crate::models::Metric>,
    /// Aggregated stats for total realtime bandwidth.
    #[serde(rename = "realtimeBandwidthTotal")]
    #[serde(default = "default_realtime_bandwidth_total")]
    pub realtime_bandwidth_total: i64,
}

fn default_bandwidth() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_users() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_executions() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_databases_reads() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_databases_writes() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_review_credits_total() -> i64 {
    0
}

fn default_image_transformations() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_image_transformations_total() -> i64 {
    0
}

fn default_screenshots_generated() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_screenshots_generated_total() -> i64 {
    0
}

fn default_users_total() -> i64 {
    0
}

fn default_executions_total() -> i64 {
    0
}

fn default_executions_mb_seconds_total() -> i64 {
    0
}

fn default_builds_mb_seconds_total() -> i64 {
    0
}

fn default_files_storage_total() -> i64 {
    0
}

fn default_builds_storage_total() -> i64 {
    0
}

fn default_deployments_storage_total() -> i64 {
    0
}

fn default_databases_storage_total() -> i64 {
    0
}

fn default_databases_reads_total() -> i64 {
    0
}

fn default_databases_writes_total() -> i64 {
    0
}

fn default_backups_storage_total() -> i64 {
    0
}

fn default_avatars_storage_total() -> i64 {
    0
}

fn default_videos_storage_total() -> i64 {
    0
}

fn default_storage_total() -> i64 {
    0
}

fn default_auth_phone_total() -> i64 {
    0
}

fn default_auth_phone_estimate() -> i64 {
    0
}

fn default_projects() -> Vec<crate::models::UsageOrganizationProject> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_realtime_connections() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_realtime_connections_total() -> i64 {
    0
}

fn default_realtime_messages() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_realtime_messages_total() -> i64 {
    0
}

fn default_realtime_bandwidth() -> Vec<crate::models::Metric> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_realtime_bandwidth_total() -> i64 {
    0
}

impl UsageOrganization {
    /// Get bandwidth
    pub fn bandwidth(&self) -> &Vec<crate::models::Metric> {
        &self.bandwidth
    }

    /// Get users
    pub fn users(&self) -> &Vec<crate::models::Metric> {
        &self.users
    }

    /// Get executions
    pub fn executions(&self) -> &Vec<crate::models::Metric> {
        &self.executions
    }

    /// Get databases_reads
    pub fn databases_reads(&self) -> &Vec<crate::models::Metric> {
        &self.databases_reads
    }

    /// Get databases_writes
    pub fn databases_writes(&self) -> &Vec<crate::models::Metric> {
        &self.databases_writes
    }

    /// Get review_credits_total
    pub fn review_credits_total(&self) -> &i64 {
        &self.review_credits_total
    }

    /// Get image_transformations
    pub fn image_transformations(&self) -> &Vec<crate::models::Metric> {
        &self.image_transformations
    }

    /// Get image_transformations_total
    pub fn image_transformations_total(&self) -> &i64 {
        &self.image_transformations_total
    }

    /// Get screenshots_generated
    pub fn screenshots_generated(&self) -> &Vec<crate::models::Metric> {
        &self.screenshots_generated
    }

    /// Get screenshots_generated_total
    pub fn screenshots_generated_total(&self) -> &i64 {
        &self.screenshots_generated_total
    }

    /// Get users_total
    pub fn users_total(&self) -> &i64 {
        &self.users_total
    }

    /// Get executions_total
    pub fn executions_total(&self) -> &i64 {
        &self.executions_total
    }

    /// Get executions_mb_seconds_total
    pub fn executions_mb_seconds_total(&self) -> &i64 {
        &self.executions_mb_seconds_total
    }

    /// Get builds_mb_seconds_total
    pub fn builds_mb_seconds_total(&self) -> &i64 {
        &self.builds_mb_seconds_total
    }

    /// Get files_storage_total
    pub fn files_storage_total(&self) -> &i64 {
        &self.files_storage_total
    }

    /// Get builds_storage_total
    pub fn builds_storage_total(&self) -> &i64 {
        &self.builds_storage_total
    }

    /// Get deployments_storage_total
    pub fn deployments_storage_total(&self) -> &i64 {
        &self.deployments_storage_total
    }

    /// Get databases_storage_total
    pub fn databases_storage_total(&self) -> &i64 {
        &self.databases_storage_total
    }

    /// Get databases_reads_total
    pub fn databases_reads_total(&self) -> &i64 {
        &self.databases_reads_total
    }

    /// Get databases_writes_total
    pub fn databases_writes_total(&self) -> &i64 {
        &self.databases_writes_total
    }

    /// Get backups_storage_total
    pub fn backups_storage_total(&self) -> &i64 {
        &self.backups_storage_total
    }

    /// Get avatars_storage_total
    pub fn avatars_storage_total(&self) -> &i64 {
        &self.avatars_storage_total
    }

    /// Get videos_storage_total
    pub fn videos_storage_total(&self) -> &i64 {
        &self.videos_storage_total
    }

    /// Get storage_total
    pub fn storage_total(&self) -> &i64 {
        &self.storage_total
    }

    /// Get auth_phone_total
    pub fn auth_phone_total(&self) -> &i64 {
        &self.auth_phone_total
    }

    /// Get auth_phone_estimate
    pub fn auth_phone_estimate(&self) -> &i64 {
        &self.auth_phone_estimate
    }

    /// Get projects
    pub fn projects(&self) -> &Vec<crate::models::UsageOrganizationProject> {
        &self.projects
    }

    /// Get realtime_connections
    pub fn realtime_connections(&self) -> &Vec<crate::models::Metric> {
        &self.realtime_connections
    }

    /// Get realtime_connections_total
    pub fn realtime_connections_total(&self) -> &i64 {
        &self.realtime_connections_total
    }

    /// Get realtime_messages
    pub fn realtime_messages(&self) -> &Vec<crate::models::Metric> {
        &self.realtime_messages
    }

    /// Get realtime_messages_total
    pub fn realtime_messages_total(&self) -> &i64 {
        &self.realtime_messages_total
    }

    /// Get realtime_bandwidth
    pub fn realtime_bandwidth(&self) -> &Vec<crate::models::Metric> {
        &self.realtime_bandwidth
    }

    /// Get realtime_bandwidth_total
    pub fn realtime_bandwidth_total(&self) -> &i64 {
        &self.realtime_bandwidth_total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_organization_creation() {
        let _model = <UsageOrganization as Default>::default();
        let _ = _model.bandwidth();
        let _ = _model.users();
        let _ = _model.executions();
        let _ = _model.databases_reads();
        let _ = _model.databases_writes();
        let _ = _model.review_credits_total();
        let _ = _model.image_transformations();
        let _ = _model.image_transformations_total();
        let _ = _model.screenshots_generated();
        let _ = _model.screenshots_generated_total();
        let _ = _model.users_total();
        let _ = _model.executions_total();
        let _ = _model.executions_mb_seconds_total();
        let _ = _model.builds_mb_seconds_total();
        let _ = _model.files_storage_total();
        let _ = _model.builds_storage_total();
        let _ = _model.deployments_storage_total();
        let _ = _model.databases_storage_total();
        let _ = _model.databases_reads_total();
        let _ = _model.databases_writes_total();
        let _ = _model.backups_storage_total();
        let _ = _model.avatars_storage_total();
        let _ = _model.videos_storage_total();
        let _ = _model.storage_total();
        let _ = _model.auth_phone_total();
        let _ = _model.auth_phone_estimate();
        let _ = _model.projects();
        let _ = _model.realtime_connections();
        let _ = _model.realtime_connections_total();
        let _ = _model.realtime_messages();
        let _ = _model.realtime_messages_total();
        let _ = _model.realtime_bandwidth();
        let _ = _model.realtime_bandwidth_total();
    }

    #[test]
    fn test_usage_organization_serialization() {
        let model = <UsageOrganization as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsageOrganization, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
