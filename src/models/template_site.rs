//! TemplateSite model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Template Site
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct TemplateSite {
    /// Site Template ID.
    #[serde(rename = "key")]
    #[serde(default = "default_key")]
    pub key: String,
    /// Site Template Name.
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Short description of template
    #[serde(rename = "tagline")]
    #[serde(default = "default_tagline")]
    pub tagline: String,
    /// URL hosting a template demo.
    #[serde(rename = "demoUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demo_url: Option<String>,
    /// File URL with preview screenshot in dark theme preference.
    #[serde(rename = "screenshotDark")]
    #[serde(default = "default_screenshot_dark")]
    pub screenshot_dark: String,
    /// File URL with preview screenshot in light theme preference.
    #[serde(rename = "screenshotLight")]
    #[serde(default = "default_screenshot_light")]
    pub screenshot_light: String,
    /// Site use cases.
    #[serde(rename = "useCases")]
    #[serde(default = "default_use_cases")]
    pub use_cases: Vec<String>,
    /// List of frameworks that can be used with this template.
    #[serde(rename = "frameworks")]
    #[serde(default = "default_frameworks")]
    pub frameworks: Vec<crate::models::TemplateFramework>,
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
    /// Site variables.
    #[serde(rename = "variables")]
    #[serde(default = "default_variables")]
    pub variables: Vec<crate::models::TemplateVariable>,
    /// Site scopes.
    #[serde(rename = "scopes")]
    #[serde(default = "default_scopes")]
    pub scopes: Vec<String>,
}

fn default_key() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_tagline() -> String {
    "".to_string()
}

fn default_screenshot_dark() -> String {
    "".to_string()
}

fn default_screenshot_light() -> String {
    "".to_string()
}

fn default_use_cases() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_frameworks() -> Vec<crate::models::TemplateFramework> {
    serde_json::from_value(serde_json::json!([])).unwrap()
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

impl TemplateSite {
    /// Get key
    pub fn key(&self) -> &String {
        &self.key
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get tagline
    pub fn tagline(&self) -> &String {
        &self.tagline
    }

    /// Set demo_url
    pub fn set_demo_url(mut self, demo_url: String) -> Self {
        self.demo_url = Some(demo_url);
        self
    }

    /// Get demo_url
    pub fn demo_url(&self) -> Option<&String> {
        self.demo_url.as_ref()
    }

    /// Get screenshot_dark
    pub fn screenshot_dark(&self) -> &String {
        &self.screenshot_dark
    }

    /// Get screenshot_light
    pub fn screenshot_light(&self) -> &String {
        &self.screenshot_light
    }

    /// Get use_cases
    pub fn use_cases(&self) -> &Vec<String> {
        &self.use_cases
    }

    /// Get frameworks
    pub fn frameworks(&self) -> &Vec<crate::models::TemplateFramework> {
        &self.frameworks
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
    fn test_template_site_creation() {
        let _model = <TemplateSite as Default>::default();
        let _ = _model.key();
        let _ = _model.name();
        let _ = _model.tagline();
        let _ = _model.screenshot_dark();
        let _ = _model.screenshot_light();
        let _ = _model.use_cases();
        let _ = _model.frameworks();
        let _ = _model.vcs_provider();
        let _ = _model.provider_repository_id();
        let _ = _model.provider_owner();
        let _ = _model.provider_version();
        let _ = _model.variables();
        let _ = _model.scopes();
    }

    #[test]
    fn test_template_site_serialization() {
        let model = <TemplateSite as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<TemplateSite, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
