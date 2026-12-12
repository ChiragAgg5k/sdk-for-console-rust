//! StageList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Stages List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct StageList {
    /// List of stages.
    #[serde(rename = "stages")]
    #[serde(default = "default_stages")]
    pub stages: Vec<crate::models::Stage>,
}

fn default_stages() -> Vec<crate::models::Stage> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl StageList {
    /// Get stages
    pub fn stages(&self) -> &Vec<crate::models::Stage> {
        &self.stages
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stage_list_creation() {
        let _model = <StageList as Default>::default();
        let _ = _model.stages();
    }

    #[test]
    fn test_stage_list_serialization() {
        let model = <StageList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<StageList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
