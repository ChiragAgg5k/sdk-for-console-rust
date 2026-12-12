//! Organizations service for Appwrite SDK

use crate::client::Client;

use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Organizations service allows you to manage organization billing, plans,
/// invoices, and add-ons.
#[derive(Debug, Clone)]
pub struct Organizations {
    client: Client,
}

impl Organizations {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Get a list of all the teams in which the current user is a member. You can
    /// use the parameters to filter your results.
    pub async fn list(
        &self,
        queries: Option<Vec<String>>,
        search: Option<&str>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::OrganizationList> {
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

        let path = "/organizations".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new organization.
    #[allow(clippy::too_many_arguments)]
    pub async fn create(
        &self,
        organization_id: impl Into<String>,
        name: impl Into<String>,
        billing_plan: impl Into<String>,
        payment_method_id: Option<&str>,
        billing_address_id: Option<&str>,
        invites: Option<Vec<String>>,
        coupon_id: Option<&str>,
        tax_id: Option<&str>,
        budget: Option<i64>,
        platform: Option<crate::enums::Platform>,
    ) -> crate::error::Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("organizationId".to_string(), json!(organization_id.into()));
        params.insert("name".to_string(), json!(name.into()));
        params.insert("billingPlan".to_string(), json!(billing_plan.into()));
        if let Some(value) = payment_method_id {
            params.insert("paymentMethodId".to_string(), json!(value));
        }
        if let Some(value) = billing_address_id {
            params.insert("billingAddressId".to_string(), json!(value));
        }
        if let Some(value) = invites {
            params.insert(
                "invites".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = coupon_id {
            params.insert("couponId".to_string(), json!(value));
        }
        if let Some(value) = tax_id {
            params.insert("taxId".to_string(), json!(value));
        }
        if let Some(value) = budget {
            params.insert("budget".to_string(), json!(value));
        }
        if let Some(value) = platform {
            params.insert("platform".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/organizations".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get estimation for creating an organization.
    pub async fn estimation_create_organization(
        &self,
        billing_plan: impl Into<String>,
        payment_method_id: Option<&str>,
        invites: Option<Vec<String>>,
        coupon_id: Option<&str>,
        platform: Option<crate::enums::Platform>,
    ) -> crate::error::Result<crate::models::Estimation> {
        let mut params = HashMap::new();
        params.insert("billingPlan".to_string(), json!(billing_plan.into()));
        if let Some(value) = payment_method_id {
            params.insert("paymentMethodId".to_string(), json!(value));
        }
        if let Some(value) = invites {
            params.insert(
                "invites".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = coupon_id {
            params.insert("couponId".to_string(), json!(value));
        }
        if let Some(value) = platform {
            params.insert("platform".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/organizations/estimations/create-organization".to_string();

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete an organization.
    pub async fn delete(&self, organization_id: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// List all billing addons for an organization.
    pub async fn list_addons(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::AddonList> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/addons"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create the BAA billing addon for an organization.
    pub async fn create_baa_addon(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/addons/baa"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a Premium Geo DB addon for an organization.
    pub async fn create_premium_geo_db_addon(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/addons/premium-geo-db"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a Single sign-on addon for an organization. It lets the organization
    /// set up single sign-on for the Console and sign its members in through its
    /// identity providers.
    pub async fn create_sso_addon(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/addons/sso"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the details of a billing addon for an organization.
    pub async fn get_addon(
        &self,
        organization_id: impl Into<String>,
        addon_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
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

        let path = "/organizations/{organizationId}/addons/{addonId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{addonId}", &Client::encode_path(&addon_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a billing addon for an organization.
    pub async fn delete_addon(
        &self,
        organization_id: impl Into<String>,
        addon_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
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

        let path = "/organizations/{organizationId}/addons/{addonId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{addonId}", &Client::encode_path(&addon_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Confirm payment for a billing addon for an organization.
    pub async fn confirm_addon_payment(
        &self,
        organization_id: impl Into<String>,
        addon_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Addon> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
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

        let path = "/organizations/{organizationId}/addons/{addonId}/confirmations"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{addonId}", &Client::encode_path(&addon_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the price details for a billing addon for an organization.
    pub async fn get_addon_price(
        &self,
        organization_id: impl Into<String>,
        addon: crate::enums::AddonKey,
    ) -> crate::error::Result<crate::models::AddonPrice> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/addons/{addon}/price"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{addon}", &Client::encode_path(&addon.to_string()));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of all aggregations for an organization.
    pub async fn list_aggregations(
        &self,
        organization_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::AggregationTeamList> {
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

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/aggregations"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a specific aggregation using it's aggregation ID.
    pub async fn get_aggregation(
        &self,
        organization_id: impl Into<String>,
        aggregation_id: impl Into<String>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> crate::error::Result<crate::models::AggregationTeam> {
        let mut params = HashMap::new();
        if let Some(value) = limit {
            params.insert("limit".to_string(), json!(value));
        }
        if let Some(value) = offset {
            params.insert("offset".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let aggregation_id = aggregation_id.into();
        if aggregation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"aggregationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/aggregations/{aggregationId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{aggregationId}", &Client::encode_path(&aggregation_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// List the alerts raised across the organization, open and resolved: its
    /// projects' monitors and its budget monitors. You see a project's alerts when
    /// your role reads that project's alerts, and budget alerts when it reads
    /// billing. Use queries to filter by monitor or status, and order by
    /// `$createdAt` for the latest first.
    pub async fn list_alerts(
        &self,
        organization_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::AlertList> {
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

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/alerts"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get one of the alerts raised across the organization by its unique ID: when
    /// it fired, its peak, and when it resolved.
    pub async fn get_alert(
        &self,
        organization_id: impl Into<String>,
        alert_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Alert> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let alert_id = alert_id.into();
        if alert_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"alertId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/alerts/{alertId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{alertId}", &Client::encode_path(&alert_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Acknowledge one of the organization's firing alerts, or undo that. Everyone
    /// who can read the alert sees who acknowledged it and when; it keeps firing
    /// until its monitor recovers. You can acknowledge the alerts you can read: a
    /// project's when your role reads that project's alerts, and budget alerts
    /// when it reads billing. A credential acting for you, such as an OAuth2 app's
    /// access token, also needs the `alerts.write` scope.
    pub async fn update_alert(
        &self,
        organization_id: impl Into<String>,
        alert_id: impl Into<String>,
        acknowledged: bool,
    ) -> crate::error::Result<crate::models::Alert> {
        let mut params = HashMap::new();
        params.insert("acknowledged".to_string(), json!(acknowledged));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let alert_id = alert_id.into();
        if alert_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"alertId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/alerts/{alertId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{alertId}", &Client::encode_path(&alert_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Set a billing address for an organization.
    pub async fn set_billing_address(
        &self,
        organization_id: impl Into<String>,
        billing_address_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Organization> {
        let mut params = HashMap::new();
        params.insert(
            "billingAddressId".to_string(),
            json!(billing_address_id.into()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/billing-address"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a team's billing address.
    pub async fn delete_billing_address(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/billing-address"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a billing address using it's ID.
    pub async fn get_billing_address(
        &self,
        organization_id: impl Into<String>,
        billing_address_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::BillingAddress> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let billing_address_id = billing_address_id.into();
        if billing_address_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"billingAddressId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/billing-addresses/{billingAddressId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace(
                "{billingAddressId}",
                &Client::encode_path(&billing_address_id),
            );

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Set the current billing email for the organization.
    pub async fn set_billing_email(
        &self,
        organization_id: impl Into<String>,
        billing_email: impl Into<String>,
    ) -> crate::error::Result<crate::models::Organization> {
        let mut params = HashMap::new();
        params.insert("billingEmail".to_string(), json!(billing_email.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/billing-email"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the budget limit for an organization, the percentages of it that
    /// raise an alert, and the organization roles those alerts are emailed to.
    pub async fn update_budget(
        &self,
        organization_id: impl Into<String>,
        budget: Option<i64>,
        alerts: Option<Vec<i64>>,
        notify: Option<Vec<String>>,
        critical: Option<Vec<i64>>,
    ) -> crate::error::Result<crate::models::Organization> {
        let mut params = HashMap::new();
        if let Some(value) = budget {
            params.insert("budget".to_string(), json!(value));
        }
        if let Some(value) = alerts {
            params.insert("alerts".to_string(), json!(value));
        }
        if let Some(value) = notify {
            params.insert(
                "notify".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = critical {
            params.insert("critical".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/budget"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// List all credits for an organization.
    pub async fn list_credits(
        &self,
        organization_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::CreditList> {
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

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/credits"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Add credit to an organization using a coupon.
    pub async fn add_credit(
        &self,
        organization_id: impl Into<String>,
        coupon_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Credit> {
        let mut params = HashMap::new();
        params.insert("couponId".to_string(), json!(coupon_id.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/credits"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get total available valid credits for an organization.
    pub async fn get_available_credits(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::CreditAvailable> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/credits/available"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get credit details.
    pub async fn get_credit(
        &self,
        organization_id: impl Into<String>,
        credit_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Credit> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let credit_id = credit_id.into();
        if credit_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"creditId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/credits/{creditId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{creditId}", &Client::encode_path(&credit_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get estimation for deleting an organization.
    pub async fn estimation_delete_organization(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::EstimationDeleteOrganization> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/estimations/delete-organization"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get estimation for updating the organization plan.
    pub async fn estimation_update_plan(
        &self,
        organization_id: impl Into<String>,
        billing_plan: impl Into<String>,
        invites: Option<Vec<String>>,
        coupon_id: Option<&str>,
    ) -> crate::error::Result<crate::models::EstimationUpdatePlan> {
        let mut params = HashMap::new();
        params.insert("billingPlan".to_string(), json!(billing_plan.into()));
        if let Some(value) = invites {
            params.insert(
                "invites".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = coupon_id {
            params.insert("couponId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/estimations/update-plan"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Submit feedback about downgrading from a paid plan to a lower tier. This
    /// helps the team understand user experience and improve the platform.
    pub async fn create_downgrade_feedback(
        &self,
        organization_id: impl Into<String>,
        reason: impl Into<String>,
        message: impl Into<String>,
        from_plan_id: impl Into<String>,
        to_plan_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::DowngradeFeedback> {
        let mut params = HashMap::new();
        params.insert("reason".to_string(), json!(reason.into()));
        params.insert("message".to_string(), json!(message.into()));
        params.insert("fromPlanId".to_string(), json!(from_plan_id.into()));
        params.insert("toPlanId".to_string(), json!(to_plan_id.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/feedbacks/downgrade"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// List all invoices for an organization.
    pub async fn list_invoices(
        &self,
        organization_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::InvoiceList> {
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

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/invoices"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get an invoice by its unique ID.
    pub async fn get_invoice(
        &self,
        organization_id: impl Into<String>,
        invoice_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Invoice> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let invoice_id = invoice_id.into();
        if invoice_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"invoiceId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/invoices/{invoiceId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{invoiceId}", &Client::encode_path(&invoice_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Download invoice in PDF
    pub async fn get_invoice_download(
        &self,
        organization_id: impl Into<String>,
        invoice_id: impl Into<String>,
    ) -> crate::error::Result<Vec<u8>> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "*/*".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let invoice_id = invoice_id.into();
        if invoice_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"invoiceId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/invoices/{invoiceId}/download"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{invoiceId}", &Client::encode_path(&invoice_id));

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Initiate payment for failed invoice to pay live from console
    pub async fn create_invoice_payment(
        &self,
        organization_id: impl Into<String>,
        invoice_id: impl Into<String>,
        payment_method_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Invoice> {
        let mut params = HashMap::new();
        params.insert(
            "paymentMethodId".to_string(),
            json!(payment_method_id.into()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let invoice_id = invoice_id.into();
        if invoice_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"invoiceId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/invoices/{invoiceId}/payments"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{invoiceId}", &Client::encode_path(&invoice_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Validates the payment linked with the invoice and updates the invoice
    /// status if the payment status is changed.
    pub async fn validate_invoice(
        &self,
        organization_id: impl Into<String>,
        invoice_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Invoice> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let invoice_id = invoice_id.into();
        if invoice_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"invoiceId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/invoices/{invoiceId}/status"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{invoiceId}", &Client::encode_path(&invoice_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// View invoice in PDF
    pub async fn get_invoice_view(
        &self,
        organization_id: impl Into<String>,
        invoice_id: impl Into<String>,
    ) -> crate::error::Result<Vec<u8>> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "*/*".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let invoice_id = invoice_id.into();
        if invoice_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"invoiceId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/invoices/{invoiceId}/view"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{invoiceId}", &Client::encode_path(&invoice_id));

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// List the monitors across the organization: its projects' monitors and the
    /// budget monitors its budget settings create. You see a project's monitors
    /// when your role reads that project's monitors, and budget monitors when it
    /// reads billing. Use queries to filter by type, for example
    /// `Query.equal('type', ['budget'])`.
    pub async fn list_monitors(
        &self,
        organization_id: impl Into<String>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::MonitorList> {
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

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/monitors"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get one of the organization's monitors by its unique ID, with its state as
    /// of its last evaluation.
    pub async fn get_monitor(
        &self,
        organization_id: impl Into<String>,
        monitor_id: impl Into<String>,
        project_id: Option<&str>,
    ) -> crate::error::Result<crate::models::Monitor> {
        let mut params = HashMap::new();
        if let Some(value) = project_id {
            params.insert("projectId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let monitor_id = monitor_id.into();
        if monitor_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"monitorId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/monitors/{monitorId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace("{monitorId}", &Client::encode_path(&monitor_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Set a organization's default payment method.
    pub async fn set_default_payment_method(
        &self,
        organization_id: impl Into<String>,
        payment_method_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Organization> {
        let mut params = HashMap::new();
        params.insert(
            "paymentMethodId".to_string(),
            json!(payment_method_id.into()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/payment-method"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete the default payment method for an organization.
    pub async fn delete_default_payment_method(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Organization> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/payment-method"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Set an organization's backup payment method.
    pub async fn set_backup_payment_method(
        &self,
        organization_id: impl Into<String>,
        payment_method_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Organization> {
        let mut params = HashMap::new();
        params.insert(
            "paymentMethodId".to_string(),
            json!(payment_method_id.into()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/payment-method/backup"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a backup payment method for an organization.
    pub async fn delete_backup_payment_method(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Organization> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/payment-method/backup"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get an organization's payment method using it's payment method ID.
    pub async fn get_payment_method(
        &self,
        organization_id: impl Into<String>,
        payment_method_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::PaymentMethod> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let payment_method_id = payment_method_id.into();
        if payment_method_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"paymentMethodId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/payment-methods/{paymentMethodId}"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id))
            .replace(
                "{paymentMethodId}",
                &Client::encode_path(&payment_method_id),
            );

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the details of the current billing plan for an organization.
    pub async fn get_plan(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::BillingPlan> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/plan"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Update the billing plan for an organization.
    #[allow(clippy::too_many_arguments)]
    pub async fn update_plan(
        &self,
        organization_id: impl Into<String>,
        billing_plan: impl Into<String>,
        payment_method_id: Option<&str>,
        billing_address_id: Option<&str>,
        invites: Option<Vec<String>>,
        coupon_id: Option<&str>,
        tax_id: Option<&str>,
        budget: Option<i64>,
    ) -> crate::error::Result<crate::models::Organization> {
        let mut params = HashMap::new();
        params.insert("billingPlan".to_string(), json!(billing_plan.into()));
        if let Some(value) = payment_method_id {
            params.insert("paymentMethodId".to_string(), json!(value));
        }
        if let Some(value) = billing_address_id {
            params.insert("billingAddressId".to_string(), json!(value));
        }
        if let Some(value) = invites {
            params.insert(
                "invites".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = coupon_id {
            params.insert("couponId".to_string(), json!(value));
        }
        if let Some(value) = tax_id {
            params.insert("taxId".to_string(), json!(value));
        }
        if let Some(value) = budget {
            params.insert("budget".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/plan"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a billing plan estimation for upgrading or downgrading an
    /// organization plan.
    pub async fn create_plan_estimation(
        &self,
        organization_id: impl Into<String>,
        billing_plan: impl Into<String>,
        invites: Option<Vec<String>>,
        coupon_id: Option<&str>,
    ) -> crate::error::Result<crate::models::EstimationPlanChange> {
        let mut params = HashMap::new();
        params.insert("billingPlan".to_string(), json!(billing_plan.into()));
        if let Some(value) = invites {
            params.insert(
                "invites".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = coupon_id {
            params.insert("couponId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/plan/estimations"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get all available regions for an organization.
    pub async fn list_regions(
        &self,
        organization_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::ConsoleRegionList> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/regions"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Choose whether code reviews keep running past the plan's included review
    /// credits. When `overage` is true, reviews continue and the extra credits are
    /// billed with the organization's usage, up to its budget cap. When false,
    /// reviews stop once the included credits are used and no extra credits are
    /// billed.
    pub async fn update_review_credits(
        &self,
        organization_id: impl Into<String>,
        overage: bool,
    ) -> crate::error::Result<crate::models::Organization> {
        let mut params = HashMap::new();
        params.insert("overage".to_string(), json!(overage));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/review-credits"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get Scopes
    pub async fn get_scopes(
        &self,
        organization_id: impl Into<String>,
        project_id: Option<&str>,
    ) -> crate::error::Result<crate::models::Roles> {
        let mut params = HashMap::new();
        if let Some(value) = project_id {
            params.insert("projectId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/roles"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Set an organization's billing tax ID.
    pub async fn set_billing_tax_id(
        &self,
        organization_id: impl Into<String>,
        tax_id: Option<&str>,
    ) -> crate::error::Result<crate::models::Organization> {
        let mut params = HashMap::new();
        if let Some(value) = tax_id {
            params.insert("taxId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/taxId"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get the usage data for an organization.
    pub async fn get_usage(
        &self,
        organization_id: impl Into<String>,
        start_date: Option<&str>,
        end_date: Option<&str>,
    ) -> crate::error::Result<crate::models::UsageOrganization> {
        let mut params = HashMap::new();
        if let Some(value) = start_date {
            params.insert("startDate".to_string(), json!(value));
        }
        if let Some(value) = end_date {
            params.insert("endDate".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/usage"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Validate payment for team after creation or upgrade.
    pub async fn validate_payment(
        &self,
        organization_id: impl Into<String>,
        invites: Option<Vec<String>>,
    ) -> crate::error::Result<crate::models::Organization> {
        let mut params = HashMap::new();
        if let Some(value) = invites {
            params.insert(
                "invites".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let organization_id = organization_id.into();
        if organization_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"organizationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/organizations/{organizationId}/validate"
            .to_string()
            .replace("{organizationId}", &Client::encode_path(&organization_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Organizations {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_organizations_creation() {
        let client = Client::new();
        let service = Organizations::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
