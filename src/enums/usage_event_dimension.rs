use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum UsageEventDimension {
    #[serde(rename = "path")]
    #[default]
    Path,
    #[serde(rename = "method")]
    Method,
    #[serde(rename = "status")]
    Status,
    #[serde(rename = "service")]
    Service,
    #[serde(rename = "resourceType")]
    ResourceType,
    #[serde(rename = "country")]
    Country,
    #[serde(rename = "continentCode")]
    ContinentCode,
    #[serde(rename = "city")]
    City,
    #[serde(rename = "region")]
    Region,
    #[serde(rename = "hostname")]
    Hostname,
    #[serde(rename = "ip")]
    Ip,
    #[serde(rename = "osName")]
    OsName,
    #[serde(rename = "clientType")]
    ClientType,
    #[serde(rename = "clientName")]
    ClientName,
    #[serde(rename = "deviceName")]
    DeviceName,
    #[serde(rename = "sdk")]
    Sdk,
    #[serde(rename = "sdkVersion")]
    SdkVersion,
    #[serde(rename = "teamId")]
    TeamId,
    #[serde(rename = "resourceId")]
    ResourceId,
    #[serde(rename = "protocol")]
    Protocol,
    #[serde(rename = "queryKeys")]
    QueryKeys,
    #[serde(rename = "accept")]
    Accept,
    #[serde(rename = "acceptLanguage")]
    AcceptLanguage,
    #[serde(rename = "postalCode")]
    PostalCode,
    #[serde(rename = "latitude")]
    Latitude,
    #[serde(rename = "longitude")]
    Longitude,
    #[serde(rename = "timeZone")]
    TimeZone,
    #[serde(rename = "weatherCode")]
    WeatherCode,
    #[serde(rename = "isp")]
    Isp,
    #[serde(rename = "autonomousSystemNumber")]
    AutonomousSystemNumber,
    #[serde(rename = "autonomousSystemOrganization")]
    AutonomousSystemOrganization,
    #[serde(rename = "connectionType")]
    ConnectionType,
    #[serde(rename = "connectionUsageType")]
    ConnectionUsageType,
    #[serde(rename = "connectionOrganization")]
    ConnectionOrganization,
}

impl UsageEventDimension {
    /// Get the string value of the enum
    pub fn as_str(&self) -> &str {
        match self {
            UsageEventDimension::Path => "path",
            UsageEventDimension::Method => "method",
            UsageEventDimension::Status => "status",
            UsageEventDimension::Service => "service",
            UsageEventDimension::ResourceType => "resourceType",
            UsageEventDimension::Country => "country",
            UsageEventDimension::ContinentCode => "continentCode",
            UsageEventDimension::City => "city",
            UsageEventDimension::Region => "region",
            UsageEventDimension::Hostname => "hostname",
            UsageEventDimension::Ip => "ip",
            UsageEventDimension::OsName => "osName",
            UsageEventDimension::ClientType => "clientType",
            UsageEventDimension::ClientName => "clientName",
            UsageEventDimension::DeviceName => "deviceName",
            UsageEventDimension::Sdk => "sdk",
            UsageEventDimension::SdkVersion => "sdkVersion",
            UsageEventDimension::TeamId => "teamId",
            UsageEventDimension::ResourceId => "resourceId",
            UsageEventDimension::Protocol => "protocol",
            UsageEventDimension::QueryKeys => "queryKeys",
            UsageEventDimension::Accept => "accept",
            UsageEventDimension::AcceptLanguage => "acceptLanguage",
            UsageEventDimension::PostalCode => "postalCode",
            UsageEventDimension::Latitude => "latitude",
            UsageEventDimension::Longitude => "longitude",
            UsageEventDimension::TimeZone => "timeZone",
            UsageEventDimension::WeatherCode => "weatherCode",
            UsageEventDimension::Isp => "isp",
            UsageEventDimension::AutonomousSystemNumber => "autonomousSystemNumber",
            UsageEventDimension::AutonomousSystemOrganization => "autonomousSystemOrganization",
            UsageEventDimension::ConnectionType => "connectionType",
            UsageEventDimension::ConnectionUsageType => "connectionUsageType",
            UsageEventDimension::ConnectionOrganization => "connectionOrganization",
        }
    }
}

impl std::fmt::Display for UsageEventDimension {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
