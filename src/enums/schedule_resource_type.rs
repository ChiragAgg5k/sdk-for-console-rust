use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ScheduleResourceType {
    #[serde(rename = "function")]
    #[default]
    Function,
    #[serde(rename = "execution")]
    Execution,
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "backup")]
    Backup,
}

impl ScheduleResourceType {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            ScheduleResourceType::Function => "function",
            ScheduleResourceType::Execution => "execution",
            ScheduleResourceType::Message => "message",
            ScheduleResourceType::Backup => "backup",
        }
    }
}

impl std::fmt::Display for ScheduleResourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
