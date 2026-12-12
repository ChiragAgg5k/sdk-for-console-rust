//! Projects service for Appwrite SDK

use crate::client::Client;

use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Project service allows you to manage all the projects in your Appwrite
/// server.
#[derive(Debug, Clone)]
pub struct Projects {
    client: Client,
}

impl Projects {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List all billing addons for a project.
    pub async fn list_addons(
        &self,
        project_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::AddonList> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/addons"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create an LDAP addon for a project. It lets the project, and its
    /// environments, sign users in with an LDAP directory.
    pub async fn create_ldap_addon(
        &self,
        project_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/addons/ldap"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a Premium Geo DB addon for a project.
    pub async fn create_premium_geo_db_addon(
        &self,
        project_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/addons/premium-geo-db"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a Single sign-on addon for a project. It lets the teams of the
    /// project, and of its environments, set up single sign-on.
    pub async fn create_sso_addon(
        &self,
        project_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/addons/sso"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the details of a billing addon for a project.
    pub async fn get_addon(
        &self,
        project_id: impl Into<String>,
        addon_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let addon_id = addon_id.into();
        if addon_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"addonId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/addons/{addonId}"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id))
            .replace("{addonId}", &Client::encode_path(&addon_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a billing addon for a project.
    pub async fn delete_addon(
        &self,
        project_id: impl Into<String>,
        addon_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let addon_id = addon_id.into();
        if addon_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"addonId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/addons/{addonId}"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id))
            .replace("{addonId}", &Client::encode_path(&addon_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Confirm payment for a billing addon for a project.
    pub async fn confirm_addon_payment(
        &self,
        project_id: impl Into<String>,
        addon_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let addon_id = addon_id.into();
        if addon_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"addonId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/addons/{addonId}/confirmations"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id))
            .replace("{addonId}", &Client::encode_path(&addon_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the price details for a billing addon for a project, including the
    /// prorated amount for the remaining days in the current billing cycle.
    pub async fn get_addon_price(
        &self,
        project_id: impl Into<String>,
        addon: impl Into<String>,
    ) -> crate::error::Result<crate::models::AddonPrice> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let addon = addon.into();
        if addon.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"addon\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/addons/{addon}/price"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id))
            .replace("{addon}", &Client::encode_path(&addon));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all the project's schedules. You can use the query params to
    /// filter your results.
    pub async fn list_schedules(
        &self,
        project_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::ScheduleList> {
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

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/schedules"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new schedule for a resource.
    #[allow(clippy::too_many_arguments)]
    pub async fn create_schedule(
        &self,
        project_id: impl Into<String>,
        resource_type: crate::enums::ScheduleResourceType,
        resource_id: impl Into<String>,
        schedule: Option<&str>,
        active: Option<bool>,
        data: Option<serde_json::Value>,
        interval: Option<i64>,
    ) -> crate::error::Result<crate::models::Schedule> {
        let mut params = HashMap::new();
        params.insert("resourceType".to_string(), json!(resource_type));
        params.insert("resourceId".to_string(), json!(resource_id.into()));
        if let Some(value) = schedule {
            params.insert("schedule".to_string(), json!(value));
        }
        if let Some(value) = active {
            params.insert("active".to_string(), json!(value));
        }
        if let Some(value) = data {
            params.insert("data".to_string(), json!(value));
        }
        if let Some(value) = interval {
            params.insert("interval".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/schedules"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a schedule by its unique ID.
    pub async fn get_schedule(
        &self,
        project_id: impl Into<String>,
        schedule_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Schedule> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let schedule_id = schedule_id.into();
        if schedule_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"scheduleId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/schedules/{scheduleId}"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id))
            .replace("{scheduleId}", &Client::encode_path(&schedule_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the onboarding stages for the current project, including each stage’s
    /// SDK method key and status (for example pending, completed, or skipped).
    pub async fn list_stages(
        &self,
        project_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::StageList> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/stages"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update an onboarding stage for the current project. Use this endpoint to
    /// skip a stage or leave it unchanged without performing the related API
    /// action.
    pub async fn update_stage(
        &self,
        project_id: impl Into<String>,
        stage_id: impl Into<String>,
        skip: Option<bool>,
    ) -> crate::error::Result<crate::models::Stage> {
        let mut params = HashMap::new();
        if let Some(value) = skip {
            params.insert("skip".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let stage_id = stage_id.into();
        if stage_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"stageId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/stages/{stageId}"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id))
            .replace("{stageId}", &Client::encode_path(&stage_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the team ID of a project allowing for it to be transferred to
    /// another team.
    pub async fn update_team(
        &self,
        project_id: impl Into<String>,
        team_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Project> {
        let mut params = HashMap::new();
        params.insert("teamId".to_string(), json!(team_id.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let project_id = project_id.into();
        if project_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"projectId\"",
                None,
                String::new(),
            ));
        }

        let path = "/projects/{projectId}/team"
            .to_string()
            .replace("{projectId}", &Client::encode_path(&project_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Projects {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_projects_creation() {
        let client = Client::new();
        let service = Projects::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
