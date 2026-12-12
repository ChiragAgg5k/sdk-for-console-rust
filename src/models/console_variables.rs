//! ConsoleVariables model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Console Variables
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ConsoleVariables {
    /// CNAME target for your Appwrite custom domains.
    #[serde(rename = "_APP_DOMAIN_TARGET_CNAME")]
    #[serde(default = "default_app_domain_target_cname")]
    pub app_domain_target_cname: String,
    /// A target for your Appwrite custom domains.
    #[serde(rename = "_APP_DOMAIN_TARGET_A")]
    #[serde(default = "default_app_domain_target_a")]
    pub app_domain_target_a: String,
    /// Maximum build timeout in seconds.
    #[serde(rename = "_APP_COMPUTE_BUILD_TIMEOUT")]
    pub app_compute_build_timeout: i64,
    /// AAAA target for your Appwrite custom domains.
    #[serde(rename = "_APP_DOMAIN_TARGET_AAAA")]
    #[serde(default = "default_app_domain_target_aaaa")]
    pub app_domain_target_aaaa: String,
    /// CAA target for your Appwrite custom domains.
    #[serde(rename = "_APP_DOMAIN_TARGET_CAA")]
    #[serde(default = "default_app_domain_target_caa")]
    pub app_domain_target_caa: String,
    /// Maximum file size allowed for file upload in bytes.
    #[serde(rename = "_APP_STORAGE_LIMIT")]
    pub app_storage_limit: i64,
    /// Maximum file size allowed for deployment in bytes.
    #[serde(rename = "_APP_COMPUTE_SIZE_LIMIT")]
    pub app_compute_size_limit: i64,
    /// Defines if usage stats are enabled. This value is set to 'enabled' by
    /// default, to disable the usage stats set the value to 'disabled'.
    #[serde(rename = "_APP_USAGE_STATS")]
    #[serde(default = "default_app_usage_stats")]
    pub app_usage_stats: String,
    /// Defines if VCS (Version Control System) is enabled.
    #[serde(rename = "_APP_VCS_ENABLED")]
    #[serde(default = "default_app_vcs_enabled")]
    pub app_vcs_enabled: bool,
    /// List of configured VCS providers.
    #[serde(rename = "_APP_VCS_PROVIDERS")]
    #[serde(default = "default_app_vcs_providers")]
    pub app_vcs_providers: Vec<String>,
    /// List of configured VCS providers that support repository creation.
    #[serde(rename = "_APP_VCS_PROVIDERS_WITH_REPOSITORY_CREATION")]
    #[serde(default = "default_app_vcs_providers_with_repository_creation")]
    pub app_vcs_providers_with_repository_creation: Vec<String>,
    /// List of configured VCS providers that can host public repositories.
    #[serde(rename = "_APP_VCS_PROVIDERS_WITH_PUBLIC_REPOSITORIES")]
    #[serde(default = "default_app_vcs_providers_with_public_repositories")]
    pub app_vcs_providers_with_public_repositories: Vec<String>,
    /// Defines if main domain is configured. If so, custom domains can be created.
    #[serde(rename = "_APP_DOMAIN_ENABLED")]
    #[serde(default = "default_app_domain_enabled")]
    pub app_domain_enabled: bool,
    /// Defines if code review is enabled.
    #[serde(rename = "_APP_REVIEWS_ENABLED")]
    #[serde(default = "default_app_reviews_enabled")]
    pub app_reviews_enabled: bool,
    /// A comma separated list of domains to use for site URLs.
    #[serde(rename = "_APP_DOMAIN_SITES")]
    #[serde(default = "default_app_domain_sites")]
    pub app_domain_sites: String,
    /// A domain to use for function URLs.
    #[serde(rename = "_APP_DOMAIN_FUNCTIONS")]
    #[serde(default = "default_app_domain_functions")]
    pub app_domain_functions: String,
    /// Defines if HTTPS is enforced for all requests.
    #[serde(rename = "_APP_OPTIONS_FORCE_HTTPS")]
    #[serde(default = "default_app_options_force_https")]
    pub app_options_force_https: String,
    /// Comma-separated list of nameservers.
    #[serde(rename = "_APP_DOMAINS_NAMESERVERS")]
    #[serde(default = "default_app_domains_nameservers")]
    pub app_domains_nameservers: String,
    /// Database adapter in use.
    #[serde(rename = "_APP_DB_ADAPTER")]
    #[serde(default = "default_app_db_adapter")]
    pub app_db_adapter: String,
    /// Whether the database adapter enforces defined attributes.
    #[serde(rename = "supportForAttributes")]
    #[serde(default = "default_support_for_attributes")]
    pub support_for_attributes: bool,
    /// Whether the database adapter supports relationships.
    #[serde(rename = "supportForRelationships")]
    #[serde(default = "default_support_for_relationships")]
    pub support_for_relationships: bool,
    /// Whether the database adapter supports operators.
    #[serde(rename = "supportForOperators")]
    #[serde(default = "default_support_for_operators")]
    pub support_for_operators: bool,
    /// Whether the database adapter supports spatial attributes.
    #[serde(rename = "supportForSpatials")]
    #[serde(default = "default_support_for_spatials")]
    pub support_for_spatials: bool,
    /// Whether the database adapter supports aggregation queries.
    #[serde(rename = "supportForAggregations")]
    #[serde(default = "default_support_for_aggregations")]
    pub support_for_aggregations: bool,
    /// Whether the database adapter supports join queries.
    #[serde(rename = "supportForJoins")]
    #[serde(default = "default_support_for_joins")]
    pub support_for_joins: bool,
    /// Whether the database adapter supports spatial indexes on nullable columns.
    #[serde(rename = "supportForSpatialIndexNull")]
    #[serde(default = "default_support_for_spatial_index_null")]
    pub support_for_spatial_index_null: bool,
    /// Whether the database adapter supports fulltext wildcard search.
    #[serde(rename = "supportForFulltextWildcard")]
    #[serde(default = "default_support_for_fulltext_wildcard")]
    pub support_for_fulltext_wildcard: bool,
    /// Whether the database adapter supports multiple fulltext indexes per
    /// collection.
    #[serde(rename = "supportForMultipleFulltextIndexes")]
    #[serde(default = "default_support_for_multiple_fulltext_indexes")]
    pub support_for_multiple_fulltext_indexes: bool,
    /// Whether the database adapter supports trigram indexes.
    #[serde(rename = "supportForTrigramIndex")]
    #[serde(default = "default_support_for_trigram_index")]
    pub support_for_trigram_index: bool,
    /// Whether the database adapter supports resizing attributes.
    #[serde(rename = "supportForAttributeResizing")]
    #[serde(default = "default_support_for_attribute_resizing")]
    pub support_for_attribute_resizing: bool,
    /// Whether the database adapter supports fixed schemas with row width limits.
    #[serde(rename = "supportForSchemas")]
    #[serde(default = "default_support_for_schemas")]
    pub support_for_schemas: bool,
    /// Maximum index length supported by the database adapter.
    #[serde(rename = "maxIndexLength")]
    #[serde(default = "default_max_index_length")]
    pub max_index_length: i64,
    /// Whether the database adapter uses integer sequence IDs.
    #[serde(rename = "supportForIntegerIds")]
    #[serde(default = "default_support_for_integer_ids")]
    pub support_for_integer_ids: bool,
    /// Whether email verification for console users is required. Can be "true" or
    /// "false".
    #[serde(rename = "_APP_CONSOLE_EMAIL_VERIFICATION")]
    #[serde(default = "default_app_console_email_verification")]
    pub app_console_email_verification: String,
    /// Appwrite-owned zone for function testing email addresses, delivered to
    /// {anything}@{functionId}-{projectId}.{zone}. Empty when inbound email is not
    /// configured.
    #[serde(rename = "_APP_DOMAIN_EMAIL")]
    #[serde(default = "default_app_domain_email")]
    pub app_domain_email: String,
    /// MX target a custom inbound email (SMTP) domain must point at. Empty when
    /// inbound email is not configured.
    #[serde(rename = "_APP_DOMAIN_TARGET_SMTP")]
    #[serde(default = "default_app_domain_target_smtp")]
    pub app_domain_target_smtp: String,
}

fn default_app_domain_target_cname() -> String {
    "".to_string()
}

fn default_app_domain_target_a() -> String {
    "".to_string()
}

fn default_app_domain_target_aaaa() -> String {
    "".to_string()
}

fn default_app_domain_target_caa() -> String {
    "".to_string()
}

fn default_app_usage_stats() -> String {
    "".to_string()
}

fn default_app_vcs_enabled() -> bool {
    false
}

fn default_app_vcs_providers() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_app_vcs_providers_with_repository_creation() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_app_vcs_providers_with_public_repositories() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_app_domain_enabled() -> bool {
    false
}

fn default_app_reviews_enabled() -> bool {
    false
}

fn default_app_domain_sites() -> String {
    "".to_string()
}

fn default_app_domain_functions() -> String {
    "".to_string()
}

fn default_app_options_force_https() -> String {
    "".to_string()
}

fn default_app_domains_nameservers() -> String {
    "".to_string()
}

fn default_app_db_adapter() -> String {
    "mariadb".to_string()
}

fn default_support_for_attributes() -> bool {
    true
}

fn default_support_for_relationships() -> bool {
    true
}

fn default_support_for_operators() -> bool {
    true
}

fn default_support_for_spatials() -> bool {
    true
}

fn default_support_for_aggregations() -> bool {
    true
}

fn default_support_for_joins() -> bool {
    true
}

fn default_support_for_spatial_index_null() -> bool {
    false
}

fn default_support_for_fulltext_wildcard() -> bool {
    true
}

fn default_support_for_multiple_fulltext_indexes() -> bool {
    true
}

fn default_support_for_trigram_index() -> bool {
    false
}

fn default_support_for_attribute_resizing() -> bool {
    true
}

fn default_support_for_schemas() -> bool {
    true
}

fn default_max_index_length() -> i64 {
    768
}

fn default_support_for_integer_ids() -> bool {
    true
}

fn default_app_console_email_verification() -> String {
    "".to_string()
}

fn default_app_domain_email() -> String {
    "".to_string()
}

fn default_app_domain_target_smtp() -> String {
    "".to_string()
}

impl ConsoleVariables {
    /// Get app_domain_target_cname
    pub fn app_domain_target_cname(&self) -> &String {
        &self.app_domain_target_cname
    }

    /// Get app_domain_target_a
    pub fn app_domain_target_a(&self) -> &String {
        &self.app_domain_target_a
    }

    /// Get app_compute_build_timeout
    pub fn app_compute_build_timeout(&self) -> &i64 {
        &self.app_compute_build_timeout
    }

    /// Get app_domain_target_aaaa
    pub fn app_domain_target_aaaa(&self) -> &String {
        &self.app_domain_target_aaaa
    }

    /// Get app_domain_target_caa
    pub fn app_domain_target_caa(&self) -> &String {
        &self.app_domain_target_caa
    }

    /// Get app_storage_limit
    pub fn app_storage_limit(&self) -> &i64 {
        &self.app_storage_limit
    }

    /// Get app_compute_size_limit
    pub fn app_compute_size_limit(&self) -> &i64 {
        &self.app_compute_size_limit
    }

    /// Get app_usage_stats
    pub fn app_usage_stats(&self) -> &String {
        &self.app_usage_stats
    }

    /// Get app_vcs_enabled
    pub fn app_vcs_enabled(&self) -> &bool {
        &self.app_vcs_enabled
    }

    /// Get app_vcs_providers
    pub fn app_vcs_providers(&self) -> &Vec<String> {
        &self.app_vcs_providers
    }

    /// Get app_vcs_providers_with_repository_creation
    pub fn app_vcs_providers_with_repository_creation(&self) -> &Vec<String> {
        &self.app_vcs_providers_with_repository_creation
    }

    /// Get app_vcs_providers_with_public_repositories
    pub fn app_vcs_providers_with_public_repositories(&self) -> &Vec<String> {
        &self.app_vcs_providers_with_public_repositories
    }

    /// Get app_domain_enabled
    pub fn app_domain_enabled(&self) -> &bool {
        &self.app_domain_enabled
    }

    /// Get app_reviews_enabled
    pub fn app_reviews_enabled(&self) -> &bool {
        &self.app_reviews_enabled
    }

    /// Get app_domain_sites
    pub fn app_domain_sites(&self) -> &String {
        &self.app_domain_sites
    }

    /// Get app_domain_functions
    pub fn app_domain_functions(&self) -> &String {
        &self.app_domain_functions
    }

    /// Get app_options_force_https
    pub fn app_options_force_https(&self) -> &String {
        &self.app_options_force_https
    }

    /// Get app_domains_nameservers
    pub fn app_domains_nameservers(&self) -> &String {
        &self.app_domains_nameservers
    }

    /// Get app_db_adapter
    pub fn app_db_adapter(&self) -> &String {
        &self.app_db_adapter
    }

    /// Get support_for_attributes
    pub fn support_for_attributes(&self) -> &bool {
        &self.support_for_attributes
    }

    /// Get support_for_relationships
    pub fn support_for_relationships(&self) -> &bool {
        &self.support_for_relationships
    }

    /// Get support_for_operators
    pub fn support_for_operators(&self) -> &bool {
        &self.support_for_operators
    }

    /// Get support_for_spatials
    pub fn support_for_spatials(&self) -> &bool {
        &self.support_for_spatials
    }

    /// Get support_for_aggregations
    pub fn support_for_aggregations(&self) -> &bool {
        &self.support_for_aggregations
    }

    /// Get support_for_joins
    pub fn support_for_joins(&self) -> &bool {
        &self.support_for_joins
    }

    /// Get support_for_spatial_index_null
    pub fn support_for_spatial_index_null(&self) -> &bool {
        &self.support_for_spatial_index_null
    }

    /// Get support_for_fulltext_wildcard
    pub fn support_for_fulltext_wildcard(&self) -> &bool {
        &self.support_for_fulltext_wildcard
    }

    /// Get support_for_multiple_fulltext_indexes
    pub fn support_for_multiple_fulltext_indexes(&self) -> &bool {
        &self.support_for_multiple_fulltext_indexes
    }

    /// Get support_for_trigram_index
    pub fn support_for_trigram_index(&self) -> &bool {
        &self.support_for_trigram_index
    }

    /// Get support_for_attribute_resizing
    pub fn support_for_attribute_resizing(&self) -> &bool {
        &self.support_for_attribute_resizing
    }

    /// Get support_for_schemas
    pub fn support_for_schemas(&self) -> &bool {
        &self.support_for_schemas
    }

    /// Get max_index_length
    pub fn max_index_length(&self) -> &i64 {
        &self.max_index_length
    }

    /// Get support_for_integer_ids
    pub fn support_for_integer_ids(&self) -> &bool {
        &self.support_for_integer_ids
    }

    /// Get app_console_email_verification
    pub fn app_console_email_verification(&self) -> &String {
        &self.app_console_email_verification
    }

    /// Get app_domain_email
    pub fn app_domain_email(&self) -> &String {
        &self.app_domain_email
    }

    /// Get app_domain_target_smtp
    pub fn app_domain_target_smtp(&self) -> &String {
        &self.app_domain_target_smtp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_variables_creation() {
        let _model = <ConsoleVariables as Default>::default();
        let _ = _model.app_domain_target_cname();
        let _ = _model.app_domain_target_a();
        let _ = _model.app_compute_build_timeout();
        let _ = _model.app_domain_target_aaaa();
        let _ = _model.app_domain_target_caa();
        let _ = _model.app_storage_limit();
        let _ = _model.app_compute_size_limit();
        let _ = _model.app_usage_stats();
        let _ = _model.app_vcs_enabled();
        let _ = _model.app_vcs_providers();
        let _ = _model.app_vcs_providers_with_repository_creation();
        let _ = _model.app_vcs_providers_with_public_repositories();
        let _ = _model.app_domain_enabled();
        let _ = _model.app_reviews_enabled();
        let _ = _model.app_domain_sites();
        let _ = _model.app_domain_functions();
        let _ = _model.app_options_force_https();
        let _ = _model.app_domains_nameservers();
        let _ = _model.app_db_adapter();
        let _ = _model.support_for_attributes();
        let _ = _model.support_for_relationships();
        let _ = _model.support_for_operators();
        let _ = _model.support_for_spatials();
        let _ = _model.support_for_aggregations();
        let _ = _model.support_for_joins();
        let _ = _model.support_for_spatial_index_null();
        let _ = _model.support_for_fulltext_wildcard();
        let _ = _model.support_for_multiple_fulltext_indexes();
        let _ = _model.support_for_trigram_index();
        let _ = _model.support_for_attribute_resizing();
        let _ = _model.support_for_schemas();
        let _ = _model.max_index_length();
        let _ = _model.support_for_integer_ids();
        let _ = _model.app_console_email_verification();
        let _ = _model.app_domain_email();
        let _ = _model.app_domain_target_smtp();
    }

    #[test]
    fn test_console_variables_serialization() {
        let model = <ConsoleVariables as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ConsoleVariables, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
