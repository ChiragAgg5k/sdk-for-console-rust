//! TemplateRuntime model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Template Runtime
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct TemplateRuntime {
    /// Runtime Name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// The build command used to build the deployment.
    #[serde(rename = "commands")]
    #[serde(default = "default_commands")]
    pub commands: String,
    /// The entrypoint file used to execute the deployment.
    #[serde(rename = "entrypoint")]
    #[serde(default = "default_entrypoint")]
    pub entrypoint: String,
    /// Path to function in VCS (Version Control System) repository
    #[serde(rename = "providerRootDirectory")]
    #[serde(default = "default_provider_root_directory")]
    pub provider_root_directory: String,
}

fn default_name() -> String {
    "".to_string()
}

fn default_commands() -> String {
    "".to_string()
}

fn default_entrypoint() -> String {
    "".to_string()
}

fn default_provider_root_directory() -> String {
    "".to_string()
}

impl TemplateRuntime {
    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get commands
    pub fn commands(&self) -> &String {
        &self.commands
    }

    /// Get entrypoint
    pub fn entrypoint(&self) -> &String {
        &self.entrypoint
    }

    /// Get provider_root_directory
    pub fn provider_root_directory(&self) -> &String {
        &self.provider_root_directory
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_runtime_creation() {
        let _model = <TemplateRuntime as Default>::default();
        let _ = _model.name();
        let _ = _model.commands();
        let _ = _model.entrypoint();
        let _ = _model.provider_root_directory();
    }

    #[test]
    fn test_template_runtime_serialization() {
        let model = <TemplateRuntime as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<TemplateRuntime, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
