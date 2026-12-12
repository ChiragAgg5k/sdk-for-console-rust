//! TemplateFramework model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Template Framework
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct TemplateFramework {
    /// Parent framework key.
    #[serde(rename = "key")]
    #[serde(default = "default_key")]
    pub key: String,
    /// Framework Name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// The install command used to install the dependencies.
    #[serde(rename = "installCommand")]
    #[serde(default = "default_install_command")]
    pub install_command: String,
    /// The build command used to build the deployment.
    #[serde(rename = "buildCommand")]
    #[serde(default = "default_build_command")]
    pub build_command: String,
    /// The output directory to store the build output.
    #[serde(rename = "outputDirectory")]
    #[serde(default = "default_output_directory")]
    pub output_directory: String,
    /// Path to site in VCS (Version Control System) repository
    #[serde(rename = "providerRootDirectory")]
    #[serde(default = "default_provider_root_directory")]
    pub provider_root_directory: String,
    /// Runtime used during build step of template.
    #[serde(rename = "buildRuntime")]
    #[serde(default = "default_build_runtime")]
    pub build_runtime: String,
    /// Site framework runtime
    #[serde(rename = "adapter")]
    #[serde(default = "default_adapter")]
    pub adapter: String,
    /// Fallback file for SPA. Only relevant for static serve runtime.
    #[serde(rename = "fallbackFile")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_file: Option<String>,
}

fn default_key() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_install_command() -> String {
    "".to_string()
}

fn default_build_command() -> String {
    "".to_string()
}

fn default_output_directory() -> String {
    "".to_string()
}

fn default_provider_root_directory() -> String {
    "".to_string()
}

fn default_build_runtime() -> String {
    "".to_string()
}

fn default_adapter() -> String {
    "".to_string()
}

impl TemplateFramework {
    /// Get key
    pub fn key(&self) -> &String {
        &self.key
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get install_command
    pub fn install_command(&self) -> &String {
        &self.install_command
    }

    /// Get build_command
    pub fn build_command(&self) -> &String {
        &self.build_command
    }

    /// Get output_directory
    pub fn output_directory(&self) -> &String {
        &self.output_directory
    }

    /// Get provider_root_directory
    pub fn provider_root_directory(&self) -> &String {
        &self.provider_root_directory
    }

    /// Get build_runtime
    pub fn build_runtime(&self) -> &String {
        &self.build_runtime
    }

    /// Get adapter
    pub fn adapter(&self) -> &String {
        &self.adapter
    }

    /// Set fallback_file
    pub fn set_fallback_file(mut self, fallback_file: String) -> Self {
        self.fallback_file = Some(fallback_file);
        self
    }

    /// Get fallback_file
    pub fn fallback_file(&self) -> Option<&String> {
        self.fallback_file.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_framework_creation() {
        let _model = <TemplateFramework as Default>::default();
        let _ = _model.key();
        let _ = _model.name();
        let _ = _model.install_command();
        let _ = _model.build_command();
        let _ = _model.output_directory();
        let _ = _model.provider_root_directory();
        let _ = _model.build_runtime();
        let _ = _model.adapter();
    }

    #[test]
    fn test_template_framework_serialization() {
        let model = <TemplateFramework as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<TemplateFramework, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
