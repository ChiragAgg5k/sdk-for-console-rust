use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SiteTemplateUseCase {
    #[serde(rename = "portfolio")]
    #[default]
    Portfolio,
    #[serde(rename = "starter")]
    Starter,
    #[serde(rename = "events")]
    Events,
    #[serde(rename = "ecommerce")]
    Ecommerce,
    #[serde(rename = "documentation")]
    Documentation,
    #[serde(rename = "blog")]
    Blog,
    #[serde(rename = "ai")]
    Ai,
    #[serde(rename = "forms")]
    Forms,
    #[serde(rename = "dashboard")]
    Dashboard,
}

impl SiteTemplateUseCase {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            SiteTemplateUseCase::Portfolio => "portfolio",
            SiteTemplateUseCase::Starter => "starter",
            SiteTemplateUseCase::Events => "events",
            SiteTemplateUseCase::Ecommerce => "ecommerce",
            SiteTemplateUseCase::Documentation => "documentation",
            SiteTemplateUseCase::Blog => "blog",
            SiteTemplateUseCase::Ai => "ai",
            SiteTemplateUseCase::Forms => "forms",
            SiteTemplateUseCase::Dashboard => "dashboard",
        }
    }
}

impl std::fmt::Display for SiteTemplateUseCase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
