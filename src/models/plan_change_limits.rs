//! PlanChangeLimits model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// PlanChangeLimits
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct PlanChangeLimits {
    /// Whether the plan change is allowed
    #[serde(rename = "canChangePlan")]
    #[serde(default = "default_can_change_plan")]
    pub can_change_plan: bool,
    /// Active addon keys that the target plan does not support. When non-empty,
    /// `canChangePlan` is false.
    #[serde(rename = "unsupportedAddons")]
    #[serde(default = "default_unsupported_addons")]
    pub unsupported_addons: Vec<String>,
    /// Project count against the target plan limit
    #[serde(rename = "projects")]
    pub projects: crate::models::PlanChangeResourceCompliance,
    /// Organization member count against the target plan limit
    #[serde(rename = "members")]
    pub members: crate::models::PlanChangeResourceCompliance,
    /// Custom domain count against the target plan limit
    #[serde(rename = "domains")]
    pub domains: crate::models::PlanChangeResourceCompliance,
    /// HTTP, DNS, TCP and SMTP monitor count against the target plan limit
    #[serde(rename = "probes")]
    pub probes: crate::models::PlanChangeResourceCompliance,
    /// Escalation count against the target plan limit
    #[serde(rename = "escalations")]
    pub escalations: crate::models::PlanChangeResourceCompliance,
    /// Number of projects exceeding target plan limits
    #[serde(rename = "nonCompliantProjects")]
    #[serde(default = "default_non_compliant_projects")]
    pub non_compliant_projects: i64,
    /// Per-project compliance details. Populated for downgrades only.
    #[serde(rename = "projectCompliance")]
    #[serde(default = "default_project_compliance")]
    pub project_compliance: Vec<crate::models::PlanChangeProjectCompliance>,
}

fn default_can_change_plan() -> bool {
    true
}

fn default_unsupported_addons() -> Vec<String> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

fn default_non_compliant_projects() -> i64 {
    0
}

fn default_project_compliance() -> Vec<crate::models::PlanChangeProjectCompliance> {
    serde_json::from_value(serde_json::json!([])).unwrap()
}

impl PlanChangeLimits {
    /// Get can_change_plan
    pub fn can_change_plan(&self) -> &bool {
        &self.can_change_plan
    }

    /// Get unsupported_addons
    pub fn unsupported_addons(&self) -> &Vec<String> {
        &self.unsupported_addons
    }

    /// Get projects
    pub fn projects(&self) -> &crate::models::PlanChangeResourceCompliance {
        &self.projects
    }

    /// Get members
    pub fn members(&self) -> &crate::models::PlanChangeResourceCompliance {
        &self.members
    }

    /// Get domains
    pub fn domains(&self) -> &crate::models::PlanChangeResourceCompliance {
        &self.domains
    }

    /// Get probes
    pub fn probes(&self) -> &crate::models::PlanChangeResourceCompliance {
        &self.probes
    }

    /// Get escalations
    pub fn escalations(&self) -> &crate::models::PlanChangeResourceCompliance {
        &self.escalations
    }

    /// Get non_compliant_projects
    pub fn non_compliant_projects(&self) -> &i64 {
        &self.non_compliant_projects
    }

    /// Get project_compliance
    pub fn project_compliance(&self) -> &Vec<crate::models::PlanChangeProjectCompliance> {
        &self.project_compliance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_change_limits_creation() {
        let _model = <PlanChangeLimits as Default>::default();
        let _ = _model.can_change_plan();
        let _ = _model.unsupported_addons();
        let _ = _model.projects();
        let _ = _model.members();
        let _ = _model.domains();
        let _ = _model.probes();
        let _ = _model.escalations();
        let _ = _model.non_compliant_projects();
        let _ = _model.project_compliance();
    }

    #[test]
    fn test_plan_change_limits_serialization() {
        let model = <PlanChangeLimits as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<PlanChangeLimits, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
