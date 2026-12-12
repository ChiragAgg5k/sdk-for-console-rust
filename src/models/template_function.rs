//! TemplateFunction model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Template Function
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct TemplateFunction {
    /// Function Template Icon.
    #[serde(rename = "icon")]
    #[serde(default = "default_icon")]
    pub icon: String,
    /// Function Template ID.
    #[serde(rename = "id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Function Template Name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Function Template Tagline.
    #[serde(rename = "tagline")]
    #[serde(default = "default_tagline")]
    pub tagline: String,
    /// Execution permissions.
    #[serde(rename = "permissions")]
    #[serde(default = "default_permissions")]
    pub permissions: Vec<String>,
    /// Function trigger events.
    #[serde(rename = "events")]
    #[serde(default = "default_events")]
    pub events: Vec<String>,
    /// Function execution schedult in CRON format.
    #[serde(rename = "cron")]
    #[serde(default = "default_cron")]
    pub cron: String,
    /// Function execution timeout in seconds.
    #[serde(rename = "timeout")]
    #[serde(default = "default_timeout")]
    pub timeout: i64,
    /// Function use cases.
    #[serde(rename = "useCases")]
    #[serde(default = "default_use_cases")]
    pub use_cases: Vec<String>,
    /// List of runtimes that can be used with this template.
    #[serde(rename = "runtimes")]
    #[serde(default = "default_runtimes")]
    pub runtimes: Vec<crate::models::TemplateRuntime>,
    /// Function Template Instructions.
    #[serde(rename = "instructions")]
    #[serde(default = "default_instructions")]
    pub instructions: String,
    /// VCS (Version Control System) Provider.
    #[serde(rename = "vcsProvider")]
    #[serde(default = "default_vcs_provider")]
    pub vcs_provider: String,
    /// VCS (Version Control System) Repository ID
    #[serde(rename = "providerRepositoryId")]
    #[serde(default = "default_provider_repository_id")]
    pub provider_repository_id: String,
    /// VCS (Version Control System) Owner.
    #[serde(rename = "providerOwner")]
    #[serde(default = "default_provider_owner")]
    pub provider_owner: String,
    /// VCS (Version Control System) branch version (tag).
    #[serde(rename = "providerVersion")]
    #[serde(default = "default_provider_version")]
    pub provider_version: String,
    /// Function variables.
    #[serde(rename = "variables")]
    #[serde(default = "default_variables")]
    pub variables: Vec<crate::models::TemplateVariable>,
    /// Function scopes.
    #[serde(rename = "scopes")]
    #[serde(default = "default_scopes")]
    pub scopes: Vec<String>,
}

fn default_icon() -> String {
    "".to_string()
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_tagline() -> String {
    "".to_string()
}

fn default_permissions() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_events() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_cron() -> String {
    "".to_string()
}

fn default_timeout() -> i64 {
    15
}

fn default_use_cases() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_runtimes() -> Vec<crate::models::TemplateRuntime> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_instructions() -> String {
    "".to_string()
}

fn default_vcs_provider() -> String {
    "".to_string()
}

fn default_provider_repository_id() -> String {
    "".to_string()
}

fn default_provider_owner() -> String {
    "".to_string()
}

fn default_provider_version() -> String {
    "".to_string()
}

fn default_variables() -> Vec<crate::models::TemplateVariable> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_scopes() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl TemplateFunction {
    /// Get icon
    pub fn icon(&self) -> &String {
        &self.icon
    }

    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get tagline
    pub fn tagline(&self) -> &String {
        &self.tagline
    }

    /// Get permissions
    pub fn permissions(&self) -> &Vec<String> {
        &self.permissions
    }

    /// Get events
    pub fn events(&self) -> &Vec<String> {
        &self.events
    }

    /// Get cron
    pub fn cron(&self) -> &String {
        &self.cron
    }

    /// Get timeout
    pub fn timeout(&self) -> &i64 {
        &self.timeout
    }

    /// Get use_cases
    pub fn use_cases(&self) -> &Vec<String> {
        &self.use_cases
    }

    /// Get runtimes
    pub fn runtimes(&self) -> &Vec<crate::models::TemplateRuntime> {
        &self.runtimes
    }

    /// Get instructions
    pub fn instructions(&self) -> &String {
        &self.instructions
    }

    /// Get vcs_provider
    pub fn vcs_provider(&self) -> &String {
        &self.vcs_provider
    }

    /// Get provider_repository_id
    pub fn provider_repository_id(&self) -> &String {
        &self.provider_repository_id
    }

    /// Get provider_owner
    pub fn provider_owner(&self) -> &String {
        &self.provider_owner
    }

    /// Get provider_version
    pub fn provider_version(&self) -> &String {
        &self.provider_version
    }

    /// Get variables
    pub fn variables(&self) -> &Vec<crate::models::TemplateVariable> {
        &self.variables
    }

    /// Get scopes
    pub fn scopes(&self) -> &Vec<String> {
        &self.scopes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_function_creation() {
        let _model = <TemplateFunction as Default>::default();
        let _ = _model.icon();
        let _ = _model.id();
        let _ = _model.name();
        let _ = _model.tagline();
        let _ = _model.permissions();
        let _ = _model.events();
        let _ = _model.cron();
        let _ = _model.timeout();
        let _ = _model.use_cases();
        let _ = _model.runtimes();
        let _ = _model.instructions();
        let _ = _model.vcs_provider();
        let _ = _model.provider_repository_id();
        let _ = _model.provider_owner();
        let _ = _model.provider_version();
        let _ = _model.variables();
        let _ = _model.scopes();
    }

    #[test]
    fn test_template_function_serialization() {
        let model = <TemplateFunction as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<TemplateFunction, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
