//! DetectionFramework model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// DetectionFramework
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct DetectionFramework {
    /// Repository detection type.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: crate::enums::DetectionFrameworkType,
    /// Environment variables found in .env files
    #[serde(rename = "variables")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<crate::models::DetectionVariable>>,
    /// Framework
    #[serde(rename = "framework")]
    #[serde(default = "default_framework")]
    pub framework: String,
    /// Site Install Command
    #[serde(rename = "installCommand")]
    #[serde(default = "default_install_command")]
    pub install_command: String,
    /// Site Build Command
    #[serde(rename = "buildCommand")]
    #[serde(default = "default_build_command")]
    pub build_command: String,
    /// Site Output Directory
    #[serde(rename = "outputDirectory")]
    #[serde(default = "default_output_directory")]
    pub output_directory: String,
}

fn default_type() -> crate::enums::DetectionFrameworkType {
    serde_json::from_value(serde_json::json!("framework")).unwrap()
}

fn default_framework() -> String {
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

impl DetectionFramework {
    /// Get r#type
    pub fn r#type(&self) -> &crate::enums::DetectionFrameworkType {
        &self.r#type
    }

    /// Set variables
    pub fn set_variables(mut self, variables: Vec<crate::models::DetectionVariable>) -> Self {
        self.variables = Some(variables);
        self
    }

    /// Get variables
    pub fn variables(&self) -> Option<&Vec<crate::models::DetectionVariable>> {
        self.variables.as_ref()
    }

    /// Get framework
    pub fn framework(&self) -> &String {
        &self.framework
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detection_framework_creation() {
        let _model = <DetectionFramework as Default>::default();
        let _ = _model.r#type();
        let _ = _model.framework();
        let _ = _model.install_command();
        let _ = _model.build_command();
        let _ = _model.output_directory();
    }

    #[test]
    fn test_detection_framework_serialization() {
        let model = <DetectionFramework as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<DetectionFramework, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
