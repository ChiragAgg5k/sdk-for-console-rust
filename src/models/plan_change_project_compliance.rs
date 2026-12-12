//! PlanChangeProjectCompliance model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// PlanChangeProjectCompliance
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct PlanChangeProjectCompliance {
    /// Project ID
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Project name
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Whether the project complies with target plan limits
    #[serde(rename = "isCompliant")]
    #[serde(default = "default_is_compliant")]
    pub is_compliant: bool,
    /// Resource compliance details
    #[serde(rename = "resources")]
    #[serde(default = "default_resources")]
    pub resources: Vec<crate::models::PlanChangeResourceCompliance>,
    /// Failure reason when compliance could not be evaluated. Present only when
    /// the project DB or Regions API was unreachable; in that case `isCompliant`
    /// is false (fail closed) and `resources` is empty.
    #[serde(rename = "error")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_is_compliant() -> bool {
    true
}

fn default_resources() -> Vec<crate::models::PlanChangeResourceCompliance> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl PlanChangeProjectCompliance {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get is_compliant
    pub fn is_compliant(&self) -> &bool {
        &self.is_compliant
    }

    /// Get resources
    pub fn resources(&self) -> &Vec<crate::models::PlanChangeResourceCompliance> {
        &self.resources
    }

    /// Set error
    pub fn set_error(mut self, error: String) -> Self {
        self.error = Some(error);
        self
    }

    /// Get error
    pub fn error(&self) -> Option<&String> {
        self.error.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_change_project_compliance_creation() {
        let _model = <PlanChangeProjectCompliance as Default>::default();
        let _ = _model.id();
        let _ = _model.name();
        let _ = _model.is_compliant();
        let _ = _model.resources();
    }

    #[test]
    fn test_plan_change_project_compliance_serialization() {
        let model = <PlanChangeProjectCompliance as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<PlanChangeProjectCompliance, _> =
            serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
