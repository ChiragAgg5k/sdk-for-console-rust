//! Affiliates service for Appwrite SDK

use crate::client::Client;

use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Affiliates service allows you to share referral codes, track
/// conversions, and apply earned credits.
#[derive(Debug, Clone)]
pub struct Affiliates {
    client: Client,
}

impl Affiliates {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List affiliate links for the current account.
    pub async fn list_links(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::AffiliateLinkList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/affiliates/links".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a shareable affiliate link for the current account. Every console
    /// user is automatically in the affiliates program.
    pub async fn create_link(
        &self,
        link_id: impl Into<String>,
        name: Option<&str>,
    ) -> crate::error::Result<crate::models::AffiliateLink> {
        let mut params = HashMap::new();
        params.insert("linkId".to_string(), json!(link_id.into()));
        if let Some(value) = name {
            params.insert("name".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/affiliates/links".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a single affiliate link owned by the current account.
    pub async fn get_link(
        &self,
        link_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::AffiliateLink> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let link_id = link_id.into();
        if link_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"linkId\"",
                None,
                String::new(),
            ));
        }

        let path = "/affiliates/links/{linkId}"
            .to_string()
            .replace("{linkId}", &Client::encode_path(&link_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete an affiliate link owned by the current account. Existing referrals
    /// and rewards keep their stored link IDs for history.
    pub async fn delete_link(&self, link_id: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let link_id = link_id.into();
        if link_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"linkId\"",
                None,
                String::new(),
            ));
        }

        let path = "/affiliates/links/{linkId}"
            .to_string()
            .replace("{linkId}", &Client::encode_path(&link_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// List referrals attributed to the current account's affiliate links.
    /// Responses include privacy-safe metadata only (truncated user ID and signup
    /// country), never email or name. Referrals are created automatically on
    /// signup when the invite cookie is present.
    pub async fn list_referrals(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::AffiliateReferralList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/affiliates/referrals".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// List rewards earned by the current account from affiliate link conversions.
    pub async fn list_rewards(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::AffiliateRewardList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/affiliates/rewards".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Claim a pending affiliate reward by setting its status to `claimed`.
    /// Creates organization credits for the target organization. The current user
    /// must be an owner of that organization.
    pub async fn update_reward(
        &self,
        reward_id: impl Into<String>,
        status: impl Into<String>,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::AffiliateReward> {
        let mut params = HashMap::new();
        params.insert("status".to_string(), json!(status.into()));
        params.insert("organizationId".to_string(), json!(organization_id.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let reward_id = reward_id.into();
        if reward_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"rewardId\"",
                None,
                String::new(),
            ));
        }

        let path = "/affiliates/rewards/{rewardId}"
            .to_string()
            .replace("{rewardId}", &Client::encode_path(&reward_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Affiliates {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_affiliates_creation() {
        let client = Client::new();
        let service = Affiliates::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
