//! ConsoleRegion model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Region
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct ConsoleRegion {
    /// Region ID
    #[serde(rename = "$id")]
    #[serde(default = "default_id")]
    pub id: String,
    /// Region name
    #[serde(rename = "name")]
    #[serde(default = "default_name")]
    pub name: String,
    /// Does the organization have access to this region. Null when access has not
    /// been resolved.
    #[serde(rename = "available")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
    /// Does the backend support this region.
    #[serde(rename = "disabled")]
    #[serde(default = "default_disabled")]
    pub disabled: bool,
    /// Is this the region default.
    #[serde(rename = "default")]
    #[serde(default = "default_default")]
    pub default: bool,
    /// Region flag code.
    #[serde(rename = "flag")]
    #[serde(default = "default_flag")]
    pub flag: String,
}

fn default_id() -> String {
    "".to_string()
}

fn default_name() -> String {
    "".to_string()
}

fn default_disabled() -> bool {
    false
}

fn default_default() -> bool {
    false
}

fn default_flag() -> String {
    "".to_string()
}

impl ConsoleRegion {
    /// Get id
    pub fn id(&self) -> &String {
        &self.id
    }

    /// Get name
    pub fn name(&self) -> &String {
        &self.name
    }

    /// Set available
    pub fn set_available(mut self, available: bool) -> Self {
        self.available = Some(available);
        self
    }

    /// Get available
    pub fn available(&self) -> Option<&bool> {
        self.available.as_ref()
    }

    /// Get disabled
    pub fn disabled(&self) -> &bool {
        &self.disabled
    }

    /// Get default
    pub fn default(&self) -> &bool {
        &self.default
    }

    /// Get flag
    pub fn flag(&self) -> &String {
        &self.flag
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_region_creation() {
        let _model = <ConsoleRegion as Default>::default();
        let _ = _model.id();
        let _ = _model.name();
        let _ = _model.disabled();
        let _ = _model.default();
        let _ = _model.flag();
    }

    #[test]
    fn test_console_region_serialization() {
        let model = <ConsoleRegion as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<ConsoleRegion, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
