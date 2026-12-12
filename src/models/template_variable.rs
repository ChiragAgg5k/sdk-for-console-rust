//! TemplateVariable model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Template Variable
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct TemplateVariable {
    /// Variable Name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Variable Description.
    #[serde(rename = "description")]
    #[serde(default = "default_description")]
    pub description: String,
    /// Variable Value.
    #[serde(rename = "value")]
    #[serde(default = "default_value")]
    pub value: String,
    /// Variable secret flag. Secret variables can only be updated or deleted, but
    /// never read.
    #[serde(rename = "secret")]
    #[serde(default = "default_secret")]
    pub secret: bool,
    /// Variable Placeholder.
    #[serde(rename = "placeholder")]
    #[serde(default = "default_placeholder")]
    pub placeholder: String,
    /// Is the variable required?
    #[serde(rename = "required")]
    #[serde(default = "default_required")]
    pub required: bool,
    /// Variable Type.
    #[serde(rename = "type")]
    #[serde(default = "default_type")]
    pub r#type: String,
}

fn default_name() -> String {
    "".to_string()
}

fn default_description() -> String {
    "".to_string()
}

fn default_value() -> String {
    "".to_string()
}

fn default_secret() -> bool {
    false
}

fn default_placeholder() -> String {
    "".to_string()
}

fn default_required() -> bool {
    false
}

fn default_type() -> String {
    "".to_string()
}

impl TemplateVariable {
    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get description
    pub fn description(&self) -> &String {
        &self.description
    }

    /// Get value
    pub fn value(&self) -> &String {
        &self.value
    }

    /// Get secret
    pub fn secret(&self) -> &bool {
        &self.secret
    }

    /// Get placeholder
    pub fn placeholder(&self) -> &String {
        &self.placeholder
    }

    /// Get required
    pub fn required(&self) -> &bool {
        &self.required
    }

    /// Get r#type
    pub fn r#type(&self) -> &String {
        &self.r#type
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_variable_creation() {
        let _model = <TemplateVariable as Default>::default();
        let _ = _model.name();
        let _ = _model.description();
        let _ = _model.value();
        let _ = _model.secret();
        let _ = _model.placeholder();
        let _ = _model.required();
        let _ = _model.r#type();
    }

    #[test]
    fn test_template_variable_serialization() {
        let model = <TemplateVariable as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<TemplateVariable, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
