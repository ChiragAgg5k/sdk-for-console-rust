//! TemplateSiteList model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Site Templates List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct TemplateSiteList {
    /// Total number of templates that matched your query.
    #[serde(rename = "total")]
    #[serde(default = "default_total")]
    pub total: i64,
    /// List of templates.
    #[serde(rename = "templates")]
    #[serde(default = "default_templates")]
    pub templates: Vec<crate::models::TemplateSite>,
}

fn default_total() -> i64 {
    0
}

fn default_templates() -> Vec<crate::models::TemplateSite> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl TemplateSiteList {
    /// Get total
    pub fn total(&self) -> &i64 {
        &self.total
    }

    /// Get templates
    pub fn templates(&self) -> &Vec<crate::models::TemplateSite> {
        &self.templates
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_site_list_creation() {
        let _model = <TemplateSiteList as Default>::default();
        let _ = _model.total();
        let _ = _model.templates();
    }

    #[test]
    fn test_template_site_list_serialization() {
        let model = <TemplateSiteList as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<TemplateSiteList, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
