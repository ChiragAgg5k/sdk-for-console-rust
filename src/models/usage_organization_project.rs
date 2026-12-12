//! UsageOrganizationProject model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// OrganizationProject
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsageOrganizationProject {
    /// projectId
    #[serde(rename = "projectId")]
    #[serde(default = "default_project_id")]
    pub project_id: String,
    /// Aggregated stats for number of requests.
    #[serde(rename = "bandwidth")]
    #[serde(default = "default_bandwidth")]
    pub bandwidth: i64,
    /// Aggregated stats for consumed bandwidth.
    #[serde(rename = "users")]
    #[serde(default = "default_users")]
    pub users: i64,
    /// Aggregated stats for function executions.
    #[serde(rename = "executions")]
    pub executions: i64,
    /// Aggregated stats for database reads.
    #[serde(rename = "databasesReads")]
    #[serde(default = "default_databases_reads")]
    pub databases_reads: i64,
    /// Aggregated stats for database writes.
    #[serde(rename = "databasesWrites")]
    #[serde(default = "default_databases_writes")]
    pub databases_writes: i64,
    /// Aggregated stats for function executions in mb seconds.
    #[serde(rename = "executionsMBSeconds")]
    #[serde(default = "default_executions_mb_seconds")]
    pub executions_mb_seconds: i64,
    /// Aggregated stats for function builds in mb seconds.
    #[serde(rename = "buildsMBSeconds")]
    #[serde(default = "default_builds_mb_seconds")]
    pub builds_mb_seconds: i64,
    /// Aggregated stats for number of documents.
    #[serde(rename = "storage")]
    pub storage: i64,
    /// Aggregated stats for phone authentication.
    #[serde(rename = "authPhoneTotal")]
    pub auth_phone_total: i64,
    /// Aggregated stats for phone authentication estimated cost.
    #[serde(rename = "authPhoneEstimate")]
    pub auth_phone_estimate: f64,
    /// Aggregated stats for total databases reads.
    #[serde(rename = "databasesReadsTotal")]
    #[serde(default = "default_databases_reads_total")]
    pub databases_reads_total: i64,
    /// Aggregated stats for total databases writes.
    #[serde(rename = "databasesWritesTotal")]
    #[serde(default = "default_databases_writes_total")]
    pub databases_writes_total: i64,
    /// Code review credits spent by the project in the period.
    #[serde(rename = "reviewCredits")]
    #[serde(default = "default_review_credits")]
    pub review_credits: i64,
    /// Aggregated stats for file transformations.
    #[serde(rename = "imageTransformations")]
    #[serde(default = "default_image_transformations")]
    pub image_transformations: i64,
    /// Aggregated stats for total file transformations.
    #[serde(rename = "imageTransformationsTotal")]
    #[serde(default = "default_image_transformations_total")]
    pub image_transformations_total: i64,
    /// Aggregated stats for file transformations.
    #[serde(rename = "screenshotsGenerated")]
    #[serde(default = "default_screenshots_generated")]
    pub screenshots_generated: i64,
    /// Aggregated stats for total file transformations.
    #[serde(rename = "screenshotsGeneratedTotal")]
    #[serde(default = "default_screenshots_generated_total")]
    pub screenshots_generated_total: i64,
    /// Aggregated stats for realtime connections.
    #[serde(rename = "realtimeConnections")]
    #[serde(default = "default_realtime_connections")]
    pub realtime_connections: i64,
    /// Aggregated stats for realtime messages.
    #[serde(rename = "realtimeMessages")]
    #[serde(default = "default_realtime_messages")]
    pub realtime_messages: i64,
    /// Aggregated stats for realtime bandwidth.
    #[serde(rename = "realtimeBandwidth")]
    #[serde(default = "default_realtime_bandwidth")]
    pub realtime_bandwidth: i64,
}

fn default_project_id() -> String {
    "".to_string()
}

fn default_bandwidth() -> i64 {
    0
}

fn default_users() -> i64 {
    0
}

fn default_databases_reads() -> i64 {
    0
}

fn default_databases_writes() -> i64 {
    0
}

fn default_executions_mb_seconds() -> i64 {
    0
}

fn default_builds_mb_seconds() -> i64 {
    0
}

fn default_databases_reads_total() -> i64 {
    0
}

fn default_databases_writes_total() -> i64 {
    0
}

fn default_review_credits() -> i64 {
    0
}

fn default_image_transformations() -> i64 {
    0
}

fn default_image_transformations_total() -> i64 {
    0
}

fn default_screenshots_generated() -> i64 {
    0
}

fn default_screenshots_generated_total() -> i64 {
    0
}

fn default_realtime_connections() -> i64 {
    0
}

fn default_realtime_messages() -> i64 {
    0
}

fn default_realtime_bandwidth() -> i64 {
    0
}

impl UsageOrganizationProject {
    /// Get project_id
    pub fn project_id(&self) -> &String {
        &self.project_id
    }

    /// Get bandwidth
    pub fn bandwidth(&self) -> &i64 {
        &self.bandwidth
    }

    /// Get users
    pub fn users(&self) -> &i64 {
        &self.users
    }

    /// Get executions
    pub fn executions(&self) -> &i64 {
        &self.executions
    }

    /// Get databases_reads
    pub fn databases_reads(&self) -> &i64 {
        &self.databases_reads
    }

    /// Get databases_writes
    pub fn databases_writes(&self) -> &i64 {
        &self.databases_writes
    }

    /// Get executions_mb_seconds
    pub fn executions_mb_seconds(&self) -> &i64 {
        &self.executions_mb_seconds
    }

    /// Get builds_mb_seconds
    pub fn builds_mb_seconds(&self) -> &i64 {
        &self.builds_mb_seconds
    }

    /// Get storage
    pub fn storage(&self) -> &i64 {
        &self.storage
    }

    /// Get auth_phone_total
    pub fn auth_phone_total(&self) -> &i64 {
        &self.auth_phone_total
    }

    /// Get auth_phone_estimate
    pub fn auth_phone_estimate(&self) -> &f64 {
        &self.auth_phone_estimate
    }

    /// Get databases_reads_total
    pub fn databases_reads_total(&self) -> &i64 {
        &self.databases_reads_total
    }

    /// Get databases_writes_total
    pub fn databases_writes_total(&self) -> &i64 {
        &self.databases_writes_total
    }

    /// Get review_credits
    pub fn review_credits(&self) -> &i64 {
        &self.review_credits
    }

    /// Get image_transformations
    pub fn image_transformations(&self) -> &i64 {
        &self.image_transformations
    }

    /// Get image_transformations_total
    pub fn image_transformations_total(&self) -> &i64 {
        &self.image_transformations_total
    }

    /// Get screenshots_generated
    pub fn screenshots_generated(&self) -> &i64 {
        &self.screenshots_generated
    }

    /// Get screenshots_generated_total
    pub fn screenshots_generated_total(&self) -> &i64 {
        &self.screenshots_generated_total
    }

    /// Get realtime_connections
    pub fn realtime_connections(&self) -> &i64 {
        &self.realtime_connections
    }

    /// Get realtime_messages
    pub fn realtime_messages(&self) -> &i64 {
        &self.realtime_messages
    }

    /// Get realtime_bandwidth
    pub fn realtime_bandwidth(&self) -> &i64 {
        &self.realtime_bandwidth
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_organization_project_creation() {
        let _model = <UsageOrganizationProject as Default>::default();
        let _ = _model.project_id();
        let _ = _model.bandwidth();
        let _ = _model.users();
        let _ = _model.executions();
        let _ = _model.databases_reads();
        let _ = _model.databases_writes();
        let _ = _model.executions_mb_seconds();
        let _ = _model.builds_mb_seconds();
        let _ = _model.storage();
        let _ = _model.auth_phone_total();
        let _ = _model.auth_phone_estimate();
        let _ = _model.databases_reads_total();
        let _ = _model.databases_writes_total();
        let _ = _model.review_credits();
        let _ = _model.image_transformations();
        let _ = _model.image_transformations_total();
        let _ = _model.screenshots_generated();
        let _ = _model.screenshots_generated_total();
        let _ = _model.realtime_connections();
        let _ = _model.realtime_messages();
        let _ = _model.realtime_bandwidth();
    }

    #[test]
    fn test_usage_organization_project_serialization() {
        let model = <UsageOrganizationProject as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsageOrganizationProject, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
