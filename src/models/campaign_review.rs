//! CampaignReview model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Campaign Review
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct CampaignReview {
    /// Name of user
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Reviewer image
    #[serde(rename = "image")]
    #[serde(default = "default_image")]
    pub image: String,
    /// Reviewer description
    #[serde(rename = "description")]
    #[serde(default = "default_description")]
    pub description: String,
    /// Review
    #[serde(rename = "review")]
    #[serde(default = "default_review")]
    pub review: String,
}

fn default_name() -> String {
    "".to_string()
}

fn default_image() -> String {
    "".to_string()
}

fn default_description() -> String {
    "".to_string()
}

fn default_review() -> String {
    "".to_string()
}

impl CampaignReview {
    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Get image
    pub fn image(&self) -> &String {
        &self.image
    }

    /// Get description
    pub fn description(&self) -> &String {
        &self.description
    }

    /// Get review
    pub fn review(&self) -> &String {
        &self.review
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_campaign_review_creation() {
        let _model = <CampaignReview as Default>::default();
        let _ = _model.name();
        let _ = _model.image();
        let _ = _model.description();
        let _ = _model.review();
    }

    #[test]
    fn test_campaign_review_serialization() {
        let model = <CampaignReview as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<CampaignReview, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
