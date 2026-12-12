use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum UsageInterval {
    #[serde(rename = "1m")]
    #[default]
    OneMinute,
    #[serde(rename = "15m")]
    FifteenMinutes,
    #[serde(rename = "30m")]
    ThirtyMinutes,
    #[serde(rename = "1h")]
    OneHour,
    #[serde(rename = "1d")]
    OneDay,
}

impl UsageInterval {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            UsageInterval::OneMinute => "1m",
            UsageInterval::FifteenMinutes => "15m",
            UsageInterval::ThirtyMinutes => "30m",
            UsageInterval::OneHour => "1h",
            UsageInterval::OneDay => "1d",
        }
    }
}

impl std::fmt::Display for UsageInterval {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
