//! Console service for Appwrite SDK

use crate::client::Client;

use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Console service allows you to interact with console relevant
/// information.
#[derive(Debug, Clone)]
pub struct Console {
    client: Client,
}

impl Console {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Receive the details of a campaign using its ID.
    pub async fn get_campaign(
        &self,
        campaign_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Campaign> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let campaign_id = campaign_id.into();
        if campaign_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"campaignId\"",
                None,
                String::new(),
            ));
        }

        let path = "/console/campaigns/{campaignId}"
            .to_string()
            .replace("{campaignId}", &Client::encode_path(&campaign_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the details of a coupon using it's coupon ID.
    pub async fn get_coupon(
        &self,
        coupon_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Coupon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let coupon_id = coupon_id.into();
        if coupon_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"couponId\"",
                None,
                String::new(),
            ));
        }

        let path = "/console/coupons/{couponId}"
            .to_string()
            .replace("{couponId}", &Client::encode_path(&coupon_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all the project's databases. You can use the query params to
    /// filter your results. This returns every database across all types and
    /// product APIs in a single call.
    pub async fn list_databases(
        &self,
        queries: Option<Vec<String>>,
        search: Option<&str>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::DatabaseList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = search {
            params.insert("search".to_string(), json!(value));
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/databases".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// List all OAuth2 providers supported by the Appwrite server, along with the
    /// parameters required to configure each provider. The response excludes mock
    /// providers but includes sandbox providers.
    pub async fn list_o_auth2_providers(
        &self,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::ConsoleOAuth2ProviderList> {
        let mut params = HashMap::new();
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/oauth2-providers".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Return a list of all available plans.
    pub async fn get_plans(
        &self,
        platform: Option<crate::enums::Platform>,
    ) -> crate::error::Result<crate::models::BillingPlanList> {
        let mut params = HashMap::new();
        if let Some(value) = platform {
            params.insert("platform".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/plans".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the details of a plan using its plan ID.
    pub async fn get_plan(
        &self,
        plan_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::BillingPlan> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let plan_id = plan_id.into();
        if plan_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"planId\"",
                None,
                String::new(),
            ));
        }

        let path = "/console/plans/{planId}"
            .to_string()
            .replace("{planId}", &Client::encode_path(&plan_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the catalog of Postgres extensions that can be installed on a dedicated
    /// Postgres database.
    pub async fn list_postgres_extensions(
        &self,
    ) -> crate::error::Result<crate::models::PostgresExtensionList> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/postgres-extensions".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Receive the details of a program using its ID.
    pub async fn get_program(
        &self,
        program_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Program> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let program_id = program_id.into();
        if program_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"programId\"",
                None,
                String::new(),
            ));
        }

        let path = "/console/programs/{programId}"
            .to_string()
            .replace("{programId}", &Client::encode_path(&program_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new membership for an account to a program.
    pub async fn create_program_membership(
        &self,
        program_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Organization> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let program_id = program_id.into();
        if program_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"programId\"",
                None,
                String::new(),
            ));
        }

        let path = "/console/programs/{programId}/memberships"
            .to_string()
            .replace("{programId}", &Client::encode_path(&program_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get all available regions for the console.
    pub async fn list_regions(&self) -> crate::error::Result<crate::models::ConsoleRegionList> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/regions".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Check if a resource ID is available.
    pub async fn get_resource(
        &self,
        value: impl Into<String>,
        r#type: crate::enums::ConsoleResourceType,
    ) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        params.insert("value".to_string(), json!(value.into()));
        params.insert("type".to_string(), json!(r#type));
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/resources".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// List all scopes available for organization API keys, along with a
    /// description for each scope.
    pub async fn list_organization_scopes(
        &self,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::ConsoleKeyScopeList> {
        let mut params = HashMap::new();
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/scopes/organization".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// List all scopes available for project API keys, along with a description
    /// for each scope.
    pub async fn list_project_scopes(
        &self,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::ConsoleKeyScopeList> {
        let mut params = HashMap::new();
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/scopes/project".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new source.
    pub async fn create_source(
        &self,
        r#ref: Option<&str>,
        referrer: Option<&str>,
        utm_source: Option<&str>,
        utm_campaign: Option<&str>,
        utm_medium: Option<&str>,
    ) -> crate::error::Result<serde_json::Value> {
        let mut params = HashMap::new();
        if let Some(value) = r#ref {
            params.insert("ref".to_string(), json!(value));
        }
        if let Some(value) = referrer {
            params.insert("referrer".to_string(), json!(value));
        }
        if let Some(value) = utm_source {
            params.insert("utmSource".to_string(), json!(value));
        }
        if let Some(value) = utm_campaign {
            params.insert("utmCampaign".to_string(), json!(value));
        }
        if let Some(value) = utm_medium {
            params.insert("utmMedium".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/sources".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Link sources captured before sign-up to the current console user. Pass the
    /// `claim` values returned when each source was created; invalid claims,
    /// sources older than 30 days and sources already linked to a user are
    /// ignored.
    pub async fn update_sources(
        &self,
        claims: impl IntoIterator<Item = impl Into<String>>,
    ) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        params.insert(
            "claims".to_string(),
            json!(claims
                .into_iter()
                .map(|s| s.into())
                .collect::<Vec<String>>()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/sources".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Suggests column names and their size limits based on the provided table
    /// name. The API will also analyze other tables in the same database to
    /// provide context-aware suggestions, ensuring consistency across schema
    /// design. Users may optionally provide custom context to further refine the
    /// suggestions.
    pub async fn suggest_columns(
        &self,
        database_id: impl Into<String>,
        table_id: impl Into<String>,
        context: Option<&str>,
        min: Option<i64>,
        max: Option<i64>,
    ) -> crate::error::Result<crate::models::ColumnList> {
        let mut params = HashMap::new();
        params.insert("databaseId".to_string(), json!(database_id.into()));
        params.insert("tableId".to_string(), json!(table_id.into()));
        if let Some(value) = context {
            params.insert("context".to_string(), json!(value));
        }
        if let Some(value) = min {
            params.insert("min".to_string(), json!(value));
        }
        if let Some(value) = max {
            params.insert("max".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/suggestions/columns".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Suggests database indexes for table columns based on the provided table
    /// structure and existing columns. The API will also analyze the table's
    /// column types, names, and patterns to recommend optimal indexes that improve
    /// query performance for common database operations like filtering, sorting,
    /// and searching.
    pub async fn suggest_indexes(
        &self,
        database_id: impl Into<String>,
        table_id: impl Into<String>,
        min: Option<i64>,
        max: Option<i64>,
    ) -> crate::error::Result<crate::models::ColumnIndexList> {
        let mut params = HashMap::new();
        params.insert("databaseId".to_string(), json!(database_id.into()));
        params.insert("tableId".to_string(), json!(table_id.into()));
        if let Some(value) = min {
            params.insert("min".to_string(), json!(value));
        }
        if let Some(value) = max {
            params.insert("max".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/suggestions/indexes".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Suggest valid Appwrite query JSON objects for a supported list resource
    /// from free-text user intent. The endpoint picks a validator based on
    /// `resource` — for system resources it uses the static validator and its
    /// allowed attributes, and for user-owned table rows it loads the table schema
    /// and validates against those attributes at request time. The returned
    /// queries are guaranteed to parse and pass the relevant queries validator.
    pub async fn suggest_queries(
        &self,
        resource: crate::enums::QuerySuggestionResource,
        input: impl Into<String>,
        database_id: Option<&str>,
        table_id: Option<&str>,
    ) -> crate::error::Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("resource".to_string(), json!(resource));
        params.insert("input".to_string(), json!(input.into()));
        if let Some(value) = database_id {
            params.insert("databaseId".to_string(), json!(value));
        }
        if let Some(value) = table_id {
            params.insert("tableId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/suggestions/queries".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the Appwrite built-in default email template for the specified type and
    /// locale. Always returns the unmodified default, ignoring any custom project
    /// overrides.
    pub async fn get_email_template(
        &self,
        template_id: crate::enums::ProjectEmailTemplateId,
        locale: Option<crate::enums::ProjectEmailTemplateLocale>,
    ) -> crate::error::Result<crate::models::EmailTemplate> {
        let mut params = HashMap::new();
        if let Some(value) = locale {
            params.insert("locale".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/templates/email/{templateId}".to_string().replace(
            "{templateId}",
            &Client::encode_path(&template_id.to_string()),
        );

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get all Environment Variables that are relevant for the console.
    pub async fn variables(&self) -> crate::error::Result<crate::models::ConsoleVariables> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/console/variables".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Console {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_creation() {
        let client = Client::new();
        let service = Console::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
