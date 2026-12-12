//! Vcs service for Appwrite SDK

use crate::client::Client;

use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The VCS service allows you to interact with providers like GitHub, GitLab
/// etc.
#[derive(Debug, Clone)]
pub struct Vcs {
    client: Client,
}

impl Vcs {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Analyze a GitHub repository to automatically detect the programming
    /// language and runtime environment. This endpoint scans the repository's
    /// files and language statistics to determine the appropriate runtime settings
    /// for your function. The GitHub installation must be properly configured and
    /// the repository must be accessible through your installation for this
    /// endpoint to work.
    pub async fn create_repository_detection(
        &self,
        installation_id: impl Into<String>,
        provider_repository_id: impl Into<String>,
        r#type: crate::enums::VCSDetectionType,
        provider_root_directory: Option<&str>,
    ) -> crate::error::Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert(
            "providerRepositoryId".to_string(),
            json!(provider_repository_id.into()),
        );
        params.insert("type".to_string(), json!(r#type));
        if let Some(value) = provider_root_directory {
            params.insert("providerRootDirectory".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/vcs/github/installations/{installationId}/detections"
            .to_string()
            .replace("{installationId}", &Client::encode_path(&installation_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of GitHub repositories available through your installation. This
    /// endpoint returns repositories with their basic information, detected
    /// runtime environments, and latest push dates. You can optionally filter
    /// repositories using a search term. Each repository's runtime is
    /// automatically detected based on its contents and language statistics. The
    /// GitHub installation must be properly configured for this endpoint to work.
    pub async fn list_repositories(
        &self,
        installation_id: impl Into<String>,
        r#type: crate::enums::VCSDetectionType,
        search: Option<&str>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<serde_json::Value> {
        let mut params = HashMap::new();
        params.insert("type".to_string(), json!(r#type));
        if let Some(value) = search {
            params.insert("search".to_string(), json!(value));
        }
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

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/vcs/github/installations/{installationId}/providerRepositories"
            .to_string()
            .replace("{installationId}", &Client::encode_path(&installation_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new GitHub repository through your installation. This endpoint
    /// allows you to create either a public or private repository by specifying a
    /// name and visibility setting. The repository will be created under your
    /// GitHub user account or organization, depending on your installation type.
    /// The GitHub installation must be properly configured and have the necessary
    /// permissions for repository creation.
    pub async fn create_repository(
        &self,
        installation_id: impl Into<String>,
        name: impl Into<String>,
        private: bool,
        provider_namespace: Option<&str>,
    ) -> crate::error::Result<crate::models::ProviderRepository> {
        let mut params = HashMap::new();
        params.insert("name".to_string(), json!(name.into()));
        params.insert("private".to_string(), json!(private));
        if let Some(value) = provider_namespace {
            params.insert("providerNamespace".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/vcs/github/installations/{installationId}/providerRepositories"
            .to_string()
            .replace("{installationId}", &Client::encode_path(&installation_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get detailed information about a specific GitHub repository from your
    /// installation. This endpoint returns repository details including its ID,
    /// name, visibility status, organization, and latest push date. The GitHub
    /// installation must be properly configured and have access to the requested
    /// repository for this endpoint to work.
    pub async fn get_repository(
        &self,
        installation_id: impl Into<String>,
        provider_repository_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::ProviderRepository> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let provider_repository_id = provider_repository_id.into();
        if provider_repository_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"providerRepositoryId\"",
                None,
                String::new(),
            ));
        }

        let path =
            "/vcs/github/installations/{installationId}/providerRepositories/{providerRepositoryId}"
                .to_string()
                .replace("{installationId}", &Client::encode_path(&installation_id))
                .replace(
                    "{providerRepositoryId}",
                    &Client::encode_path(&provider_repository_id),
                );

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of branches from a GitHub repository in your installation. This
    /// endpoint supports filtering by a search term and pagination using query
    /// strings such as `Query.limit()`, `Query.offset()`, `Query.cursorAfter()`,
    /// and `Query.cursorBefore()`. It returns branch names along with the total
    /// number of matches. The GitHub installation must be properly configured and
    /// have access to the requested repository for this endpoint to work.
    pub async fn list_repository_branches(
        &self,
        installation_id: impl Into<String>,
        provider_repository_id: impl Into<String>,
        search: Option<&str>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::BranchList> {
        let mut params = HashMap::new();
        if let Some(value) = search {
            params.insert("search".to_string(), json!(value));
        }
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

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let provider_repository_id = provider_repository_id.into();
        if provider_repository_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"providerRepositoryId\"",
                None,
                String::new(),
            ));
        }

        let path =
            "/vcs/github/installations/{installationId}/providerRepositories/{providerRepositoryId}/branches"
                .to_string()
                .replace("{installationId}", &Client::encode_path(&installation_id))
                .replace(
                    "{providerRepositoryId}",
                    &Client::encode_path(&provider_repository_id),
                );

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a list of files and directories from a GitHub repository connected to
    /// your project. This endpoint returns the contents of a specified repository
    /// path, including file names, sizes, and whether each item is a file or
    /// directory. The GitHub installation must be properly configured and the
    /// repository must be accessible through your installation for this endpoint
    /// to work.
    pub async fn get_repository_contents(
        &self,
        installation_id: impl Into<String>,
        provider_repository_id: impl Into<String>,
        provider_root_directory: Option<&str>,
        provider_reference: Option<&str>,
    ) -> crate::error::Result<crate::models::VcsContentList> {
        let mut params = HashMap::new();
        if let Some(value) = provider_root_directory {
            params.insert("providerRootDirectory".to_string(), json!(value));
        }
        if let Some(value) = provider_reference {
            params.insert("providerReference".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let provider_repository_id = provider_repository_id.into();
        if provider_repository_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"providerRepositoryId\"",
                None,
                String::new(),
            ));
        }

        let path =
            "/vcs/github/installations/{installationId}/providerRepositories/{providerRepositoryId}/contents"
                .to_string()
                .replace("{installationId}", &Client::encode_path(&installation_id))
                .replace(
                    "{providerRepositoryId}",
                    &Client::encode_path(&provider_repository_id),
                );

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Authorize and create deployments for a GitHub pull request in your project.
    /// This endpoint allows external contributions by creating deployments from
    /// pull requests, enabling preview environments for code review. The pull
    /// request must be open and not previously authorized. The GitHub installation
    /// must be properly configured and have access to both the repository and pull
    /// request for this endpoint to work.
    pub async fn update_external_deployments(
        &self,
        installation_id: impl Into<String>,
        repository_id: impl Into<String>,
        provider_pull_request_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        params.insert(
            "providerPullRequestId".to_string(),
            json!(provider_pull_request_id.into()),
        );
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let repository_id = repository_id.into();
        if repository_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"repositoryId\"",
                None,
                String::new(),
            ));
        }

        let path = "/vcs/github/installations/{installationId}/repositories/{repositoryId}"
            .to_string()
            .replace("{installationId}", &Client::encode_path(&installation_id))
            .replace("{repositoryId}", &Client::encode_path(&repository_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// List all VCS installations configured for the current project. This
    /// endpoint returns a list of installations including their provider,
    /// organization, and other configuration details.
    pub async fn list_installations(
        &self,
        queries: Option<Vec<String>>,
        search: Option<&str>,
        total: Option<bool>,
        shared: Option<bool>,
    ) -> crate::error::Result<crate::models::InstallationList> {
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
        if let Some(value) = shared {
            params.insert("shared".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/vcs/installations".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Connect a GitHub installation that another project in the same organization
    /// already has to this project. The provider app is not installed again, so
    /// its repository access stays as it is.
    pub async fn create_installation(
        &self,
        installation_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Installation> {
        let mut params = HashMap::new();
        params.insert("installationId".to_string(), json!(installation_id.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/vcs/installations".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a VCS installation by its unique ID. This endpoint returns the
    /// installation's details including its provider, organization, and
    /// configuration.
    pub async fn get_installation(
        &self,
        installation_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Installation> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/vcs/installations/{installationId}"
            .to_string()
            .replace("{installationId}", &Client::encode_path(&installation_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a VCS installation by its unique ID. This endpoint removes the
    /// installation and all its associated repositories from the project.
    pub async fn delete_installation(
        &self,
        installation_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/vcs/installations/{installationId}"
            .to_string()
            .replace("{installationId}", &Client::encode_path(&installation_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// List provider namespaces available to a VCS installation. This can include
    /// the user personal namespace and any groups or organizations the
    /// installation can browse.
    pub async fn list_namespaces(
        &self,
        installation_id: impl Into<String>,
        search: Option<&str>,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::VcsNamespaceList> {
        let mut params = HashMap::new();
        if let Some(value) = search {
            params.insert("search".to_string(), json!(value));
        }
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

        let installation_id = installation_id.into();
        if installation_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"installationId\"",
                None,
                String::new(),
            ));
        }

        let path = "/vcs/installations/{installationId}/namespaces"
            .to_string()
            .replace("{installationId}", &Client::encode_path(&installation_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Vcs {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vcs_creation() {
        let client = Client::new();
        let service = Vcs::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
