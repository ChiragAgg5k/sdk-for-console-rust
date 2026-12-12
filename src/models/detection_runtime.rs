//! DetectionRuntime model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// DetectionRuntime
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct DetectionRuntime {
    /// Repository detection type.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: crate::enums::DetectionRuntimeType,
    /// Environment variables found in .env files
    #[serde(rename = "variables")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<crate::models::DetectionVariable>>,
    /// Runtime
    #[serde(rename = "runtime")]
    #[serde(default = "default_runtime")]
    pub runtime: String,
    /// Function Entrypoint
    #[serde(rename = "entrypoint")]
    #[serde(default = "default_entrypoint")]
    pub entrypoint: String,
    /// Function install and build commands
    #[serde(rename = "commands")]
    #[serde(default = "default_commands")]
    pub commands: String,
    /// Web framework the function code is an app of, such as `express`. Empty when
    /// none is detected.
    #[serde(rename = "framework")]
    #[serde(default = "default_framework")]
    pub framework: String,
}

fn default_type() -> crate::enums::DetectionRuntimeType {
    serde_json::from_value(serde_json::json!("runtime")).unwrap()
}

fn default_runtime() -> String {
    "".to_string()
}

fn default_entrypoint() -> String {
    "".to_string()
}

fn default_commands() -> String {
    "".to_string()
}

fn default_framework() -> String {
    "".to_string()
}

impl DetectionRuntime {
    /// Get r#type
    pub fn r#type(&self) -> &crate::enums::DetectionRuntimeType {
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

    /// Get runtime
    pub fn runtime(&self) -> &String {
        &self.runtime
    }

    /// Get entrypoint
    pub fn entrypoint(&self) -> &String {
        &self.entrypoint
    }

    /// Get commands
    pub fn commands(&self) -> &String {
        &self.commands
    }

    /// Get framework
    pub fn framework(&self) -> &String {
        &self.framework
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detection_runtime_creation() {
        let _model = <DetectionRuntime as Default>::default();
        let _ = _model.r#type();
        let _ = _model.runtime();
        let _ = _model.entrypoint();
        let _ = _model.commands();
        let _ = _model.framework();
    }

    #[test]
    fn test_detection_runtime_serialization() {
        let model = <DetectionRuntime as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<DetectionRuntime, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
