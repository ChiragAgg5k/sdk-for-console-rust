//! Campaign model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Campaign
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Campaign {
    /// Campaign ID
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Campaign template
    #[serde(rename = "template")]
    #[serde(default = "default_template")]
    pub template: String,
    /// Campaign title
    #[serde(rename = "title")]
    #[serde(default = "default_title")]
    pub title: String,
    /// Campaign description
    #[serde(rename = "description")]
    #[serde(default = "default_description")]
    pub description: String,
    /// Billing plan campaign is associated with
    #[serde(rename = "plan")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// Campaign CTA
    #[serde(rename = "cta")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cta: Option<String>,
    /// Campaign info when claimed
    #[serde(rename = "claimed")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimed: Option<String>,
    /// Campaign infor when unclaimed
    #[serde(rename = "unclaimed")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unclaimed: Option<String>,
    /// Campaign images
    #[serde(rename = "image")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<serde_json::Value>,
    /// Campaign reviews
    #[serde(rename = "reviews")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviews: Option<Vec<crate::models::CampaignReview>>,
    /// Campaign valid only for new orgs.
    #[serde(rename = "onlyNewOrgs")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_new_orgs: Option<bool>,
    /// Is footer
    #[serde(rename = "footer")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<bool>,
}

fn default_id() -> String {
    "".to_string()
}

fn default_template() -> String {
    "".to_string()
}

fn default_title() -> String {
    "".to_string()
}

fn default_description() -> String {
    "".to_string()
}

impl Campaign {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get template
    pub fn template(&self) -> &String {
        &self.template
    }

    /// Get title
    pub fn title(&self) -> &String {
        &self.title
    }

    /// Get description
    pub fn description(&self) -> &String {
        &self.description
    }

    /// Set plan
    pub fn set_plan(mut self, plan: String) -> Self {
        self.plan = Some(plan);
        self
    }

    /// Get plan
    pub fn plan(&self) -> Option<&String> {
        self.plan.as_ref()
    }

    /// Set cta
    pub fn set_cta(mut self, cta: String) -> Self {
        self.cta = Some(cta);
        self
    }

    /// Get cta
    pub fn cta(&self) -> Option<&String> {
        self.cta.as_ref()
    }

    /// Set claimed
    pub fn set_claimed(mut self, claimed: String) -> Self {
        self.claimed = Some(claimed);
        self
    }

    /// Get claimed
    pub fn claimed(&self) -> Option<&String> {
        self.claimed.as_ref()
    }

    /// Set unclaimed
    pub fn set_unclaimed(mut self, unclaimed: String) -> Self {
        self.unclaimed = Some(unclaimed);
        self
    }

    /// Get unclaimed
    pub fn unclaimed(&self) -> Option<&String> {
        self.unclaimed.as_ref()
    }

    /// Set image
    pub fn set_image(mut self, image: serde_json::Value) -> Self {
        self.image = Some(image);
        self
    }

    /// Get image
    pub fn image(&self) -> Option<&serde_json::Value> {
        self.image.as_ref()
    }

    /// Set reviews
    pub fn set_reviews(mut self, reviews: Vec<crate::models::CampaignReview>) -> Self {
        self.reviews = Some(reviews);
        self
    }

    /// Get reviews
    pub fn reviews(&self) -> Option<&Vec<crate::models::CampaignReview>> {
        self.reviews.as_ref()
    }

    /// Set only_new_orgs
    pub fn set_only_new_orgs(mut self, only_new_orgs: bool) -> Self {
        self.only_new_orgs = Some(only_new_orgs);
        self
    }

    /// Get only_new_orgs
    pub fn only_new_orgs(&self) -> Option<&bool> {
        self.only_new_orgs.as_ref()
    }

    /// Set footer
    pub fn set_footer(mut self, footer: bool) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Get footer
    pub fn footer(&self) -> Option<&bool> {
        self.footer.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_campaign_creation() {
        let _model = <Campaign as Default>::default();
        let _ = _model.id();
        let _ = _model.template();
        let _ = _model.title();
        let _ = _model.description();
    }

    #[test]
    fn test_campaign_serialization() {
        let model = <Campaign as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<Campaign, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
