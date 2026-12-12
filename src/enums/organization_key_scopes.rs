use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum OrganizationKeyScopes {
    #[serde(rename = "projects.read")]
    #[default]
    ProjectsRead,
    #[serde(rename = "projects.write")]
    ProjectsWrite,
    #[serde(rename = "organization.projects.keys.read")]
    OrganizationProjectsKeysRead,
    #[serde(rename = "organization.projects.keys.write")]
    OrganizationProjectsKeysWrite,
    #[serde(rename = "monitors.read")]
    MonitorsRead,
    #[serde(rename = "monitors.write")]
    MonitorsWrite,
    #[serde(rename = "escalations.read")]
    EscalationsRead,
    #[serde(rename = "escalations.write")]
    EscalationsWrite,
    #[serde(rename = "organization.installations.read")]
    OrganizationInstallationsRead,
    #[serde(rename = "organization.installations.write")]
    OrganizationInstallationsWrite,
    #[serde(rename = "organization.memberships.read")]
    OrganizationMembershipsRead,
    #[serde(rename = "organization.memberships.write")]
    OrganizationMembershipsWrite,
    #[serde(rename = "organization.read")]
    OrganizationRead,
    #[serde(rename = "organization.write")]
    OrganizationWrite,
    #[serde(rename = "domains.read")]
    DomainsRead,
    #[serde(rename = "domains.write")]
    DomainsWrite,
    #[serde(rename = "keys.read")]
    KeysRead,
    #[serde(rename = "keys.write")]
    KeysWrite,
}

impl OrganizationKeyScopes {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            OrganizationKeyScopes::ProjectsRead => "projects.read",
            OrganizationKeyScopes::ProjectsWrite => "projects.write",
            OrganizationKeyScopes::OrganizationProjectsKeysRead => {
                "organization.projects.keys.read"
            }
            OrganizationKeyScopes::OrganizationProjectsKeysWrite => {
                "organization.projects.keys.write"
            }
            OrganizationKeyScopes::MonitorsRead => "monitors.read",
            OrganizationKeyScopes::MonitorsWrite => "monitors.write",
            OrganizationKeyScopes::EscalationsRead => "escalations.read",
            OrganizationKeyScopes::EscalationsWrite => "escalations.write",
            OrganizationKeyScopes::OrganizationInstallationsRead => {
                "organization.installations.read"
            }
            OrganizationKeyScopes::OrganizationInstallationsWrite => {
                "organization.installations.write"
            }
            OrganizationKeyScopes::OrganizationMembershipsRead => "organization.memberships.read",
            OrganizationKeyScopes::OrganizationMembershipsWrite => "organization.memberships.write",
            OrganizationKeyScopes::OrganizationRead => "organization.read",
            OrganizationKeyScopes::OrganizationWrite => "organization.write",
            OrganizationKeyScopes::DomainsRead => "domains.read",
            OrganizationKeyScopes::DomainsWrite => "domains.write",
            OrganizationKeyScopes::KeysRead => "keys.read",
            OrganizationKeyScopes::KeysWrite => "keys.write",
        }
    }
}

impl std::fmt::Display for OrganizationKeyScopes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
