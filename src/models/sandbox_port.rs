//! SandboxPort model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// Sandbox port
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct SandboxPort {
    /// TCP port something in the sandbox listens on.
    #[serde(rename = "port")]
    #[serde(default = "default_port")]
    pub port: i64,
    /// Public preview URL of the port. It carries its own token, separate from the
    /// sandbox URL, so sharing it never grants access to commands in the sandbox.
    /// Empty where the region serves no previews.
    #[serde(rename = "url")]
    #[serde(default = "default_url")]
    pub url: String,
}

fn default_port() -> i64 {
    0
}

fn default_url() -> String {
    "".to_string()
}

impl SandboxPort {
    /// Get port
    pub fn port(&self) -> &i64 {
        &self.port
    }

    /// Get url
    pub fn url(&self) -> &String {
        &self.url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_port_creation() {
        let _model = <SandboxPort as Default>::default();
        let _ = _model.port();
        let _ = _model.url();
    }

    #[test]
    fn test_sandbox_port_serialization() {
        let model = <SandboxPort as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<SandboxPort, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
