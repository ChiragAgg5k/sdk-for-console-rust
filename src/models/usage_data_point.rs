//! UsageDataPoint model for Appwrite SDK

use serde::{Deserialize, Serialize};

/// usageDataPoint
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct UsageDataPoint {
    /// Bucket start timestamp in ISO 8601. Omitted for flat dimension aggregates.
    #[serde(rename = "time")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// Aggregated value for the point.
    #[serde(rename = "value")]
    #[serde(default = "default_value")]
    pub value: f64,
    /// Value when broken down by `path`.
    #[serde(rename = "path")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Value when broken down by `method`.
    #[serde(rename = "method")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Value when broken down by `status`.
    #[serde(rename = "status")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Value when broken down by `service`.
    #[serde(rename = "service")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// Value when broken down by `country`.
    #[serde(rename = "country")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Value when broken down by `region`.
    #[serde(rename = "region")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// Value when broken down by `hostname`.
    #[serde(rename = "hostname")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// Value when broken down by `ip`.
    #[serde(rename = "ip")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// Value when broken down by `protocol`.
    #[serde(rename = "protocol")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    /// Value when broken down by `accept`.
    #[serde(rename = "accept")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept: Option<String>,
    /// Value when broken down by `acceptLanguage`.
    #[serde(rename = "acceptLanguage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_language: Option<String>,
    /// Value when broken down by `queryKeys`.
    #[serde(rename = "queryKeys")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_keys: Option<String>,
    /// Value when broken down by `osName`.
    #[serde(rename = "osName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_name: Option<String>,
    /// Value when broken down by `clientType`.
    #[serde(rename = "clientType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_type: Option<String>,
    /// Value when broken down by `clientName`.
    #[serde(rename = "clientName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    /// Value when broken down by `sdk`.
    #[serde(rename = "sdk")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sdk: Option<String>,
    /// Value when broken down by `sdkVersion`.
    #[serde(rename = "sdkVersion")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sdk_version: Option<String>,
    /// Value when broken down by `deviceName`.
    #[serde(rename = "deviceName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_name: Option<String>,
    /// Value when broken down by `resourceId`.
    #[serde(rename = "resourceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_id: Option<String>,
    /// Value when broken down by `resourceType`.
    #[serde(rename = "resourceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_type: Option<String>,
    /// Value when broken down by `ordinal`.
    #[serde(rename = "ordinal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordinal: Option<String>,
    /// Continent code when broken down by `continentCode`.
    #[serde(rename = "continentCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continent_code: Option<String>,
    /// City name when broken down by `city`.
    #[serde(rename = "city")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Region/state chain when broken down by `subdivisions`.
    #[serde(rename = "subdivisions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subdivisions: Option<String>,
    /// Postal code when broken down by `postalCode`.
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /// Latitude when broken down by `latitude`.
    #[serde(rename = "latitude")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<String>,
    /// Longitude when broken down by `longitude`.
    #[serde(rename = "longitude")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<String>,
    /// Time zone when broken down by `timeZone`.
    #[serde(rename = "timeZone")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// Weather station code when broken down by `weatherCode`.
    #[serde(rename = "weatherCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weather_code: Option<String>,
    /// Internet service provider when broken down by `isp`.
    #[serde(rename = "isp")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isp: Option<String>,
    /// Autonomous System Number (ASN) when broken down by
    /// `autonomousSystemNumber`.
    #[serde(rename = "autonomousSystemNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autonomous_system_number: Option<String>,
    /// Organization owning the ASN when broken down by
    /// `autonomousSystemOrganization`.
    #[serde(rename = "autonomousSystemOrganization")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autonomous_system_organization: Option<String>,
    /// Connection type when broken down by `connectionType`.
    #[serde(rename = "connectionType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_type: Option<String>,
    /// Connection usage type when broken down by `connectionUsageType`.
    #[serde(rename = "connectionUsageType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_usage_type: Option<String>,
    /// Registered organization of the IP when broken down by
    /// `connectionOrganization`.
    #[serde(rename = "connectionOrganization")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_organization: Option<String>,
    /// Owning team ID when broken down by `teamId`.
    #[serde(rename = "teamId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<String>,
}

fn default_value() -> f64 {
    0.0
}

impl UsageDataPoint {
    /// Set time
    pub fn set_time(mut self, time: String) -> Self {
        self.time = Some(time);
        self
    }

    /// Get time
    pub fn time(&self) -> Option<&String> {
        self.time.as_ref()
    }

    /// Get value
    pub fn value(&self) -> &f64 {
        &self.value
    }

    /// Set path
    pub fn set_path(mut self, path: String) -> Self {
        self.path = Some(path);
        self
    }

    /// Get path
    pub fn path(&self) -> Option<&String> {
        self.path.as_ref()
    }

    /// Set method
    pub fn set_method(mut self, method: String) -> Self {
        self.method = Some(method);
        self
    }

    /// Get method
    pub fn method(&self) -> Option<&String> {
        self.method.as_ref()
    }

    /// Set status
    pub fn set_status(mut self, status: String) -> Self {
        self.status = Some(status);
        self
    }

    /// Get status
    pub fn status(&self) -> Option<&String> {
        self.status.as_ref()
    }

    /// Set service
    pub fn set_service(mut self, service: String) -> Self {
        self.service = Some(service);
        self
    }

    /// Get service
    pub fn service(&self) -> Option<&String> {
        self.service.as_ref()
    }

    /// Set country
    pub fn set_country(mut self, country: String) -> Self {
        self.country = Some(country);
        self
    }

    /// Get country
    pub fn country(&self) -> Option<&String> {
        self.country.as_ref()
    }

    /// Set region
    pub fn set_region(mut self, region: String) -> Self {
        self.region = Some(region);
        self
    }

    /// Get region
    pub fn region(&self) -> Option<&String> {
        self.region.as_ref()
    }

    /// Set hostname
    pub fn set_hostname(mut self, hostname: String) -> Self {
        self.hostname = Some(hostname);
        self
    }

    /// Get hostname
    pub fn hostname(&self) -> Option<&String> {
        self.hostname.as_ref()
    }

    /// Set ip
    pub fn set_ip(mut self, ip: String) -> Self {
        self.ip = Some(ip);
        self
    }

    /// Get ip
    pub fn ip(&self) -> Option<&String> {
        self.ip.as_ref()
    }

    /// Set protocol
    pub fn set_protocol(mut self, protocol: String) -> Self {
        self.protocol = Some(protocol);
        self
    }

    /// Get protocol
    pub fn protocol(&self) -> Option<&String> {
        self.protocol.as_ref()
    }

    /// Set accept
    pub fn set_accept(mut self, accept: String) -> Self {
        self.accept = Some(accept);
        self
    }

    /// Get accept
    pub fn accept(&self) -> Option<&String> {
        self.accept.as_ref()
    }

    /// Set accept_language
    pub fn set_accept_language(mut self, accept_language: String) -> Self {
        self.accept_language = Some(accept_language);
        self
    }

    /// Get accept_language
    pub fn accept_language(&self) -> Option<&String> {
        self.accept_language.as_ref()
    }

    /// Set query_keys
    pub fn set_query_keys(mut self, query_keys: String) -> Self {
        self.query_keys = Some(query_keys);
        self
    }

    /// Get query_keys
    pub fn query_keys(&self) -> Option<&String> {
        self.query_keys.as_ref()
    }

    /// Set os_name
    pub fn set_os_name(mut self, os_name: String) -> Self {
        self.os_name = Some(os_name);
        self
    }

    /// Get os_name
    pub fn os_name(&self) -> Option<&String> {
        self.os_name.as_ref()
    }

    /// Set client_type
    pub fn set_client_type(mut self, client_type: String) -> Self {
        self.client_type = Some(client_type);
        self
    }

    /// Get client_type
    pub fn client_type(&self) -> Option<&String> {
        self.client_type.as_ref()
    }

    /// Set client_name
    pub fn set_client_name(mut self, client_name: String) -> Self {
        self.client_name = Some(client_name);
        self
    }

    /// Get client_name
    pub fn client_name(&self) -> Option<&String> {
        self.client_name.as_ref()
    }

    /// Set sdk
    pub fn set_sdk(mut self, sdk: String) -> Self {
        self.sdk = Some(sdk);
        self
    }

    /// Get sdk
    pub fn sdk(&self) -> Option<&String> {
        self.sdk.as_ref()
    }

    /// Set sdk_version
    pub fn set_sdk_version(mut self, sdk_version: String) -> Self {
        self.sdk_version = Some(sdk_version);
        self
    }

    /// Get sdk_version
    pub fn sdk_version(&self) -> Option<&String> {
        self.sdk_version.as_ref()
    }

    /// Set device_name
    pub fn set_device_name(mut self, device_name: String) -> Self {
        self.device_name = Some(device_name);
        self
    }

    /// Get device_name
    pub fn device_name(&self) -> Option<&String> {
        self.device_name.as_ref()
    }

    /// Set resource_id
    pub fn set_resource_id(mut self, resource_id: String) -> Self {
        self.resource_id = Some(resource_id);
        self
    }

    /// Get resource_id
    pub fn resource_id(&self) -> Option<&String> {
        self.resource_id.as_ref()
    }

    /// Set resource_type
    pub fn set_resource_type(mut self, resource_type: String) -> Self {
        self.resource_type = Some(resource_type);
        self
    }

    /// Get resource_type
    pub fn resource_type(&self) -> Option<&String> {
        self.resource_type.as_ref()
    }

    /// Set ordinal
    pub fn set_ordinal(mut self, ordinal: String) -> Self {
        self.ordinal = Some(ordinal);
        self
    }

    /// Get ordinal
    pub fn ordinal(&self) -> Option<&String> {
        self.ordinal.as_ref()
    }

    /// Set continent_code
    pub fn set_continent_code(mut self, continent_code: String) -> Self {
        self.continent_code = Some(continent_code);
        self
    }

    /// Get continent_code
    pub fn continent_code(&self) -> Option<&String> {
        self.continent_code.as_ref()
    }

    /// Set city
    pub fn set_city(mut self, city: String) -> Self {
        self.city = Some(city);
        self
    }

    /// Get city
    pub fn city(&self) -> Option<&String> {
        self.city.as_ref()
    }

    /// Set subdivisions
    pub fn set_subdivisions(mut self, subdivisions: String) -> Self {
        self.subdivisions = Some(subdivisions);
        self
    }

    /// Get subdivisions
    pub fn subdivisions(&self) -> Option<&String> {
        self.subdivisions.as_ref()
    }

    /// Set postal_code
    pub fn set_postal_code(mut self, postal_code: String) -> Self {
        self.postal_code = Some(postal_code);
        self
    }

    /// Get postal_code
    pub fn postal_code(&self) -> Option<&String> {
        self.postal_code.as_ref()
    }

    /// Set latitude
    pub fn set_latitude(mut self, latitude: String) -> Self {
        self.latitude = Some(latitude);
        self
    }

    /// Get latitude
    pub fn latitude(&self) -> Option<&String> {
        self.latitude.as_ref()
    }

    /// Set longitude
    pub fn set_longitude(mut self, longitude: String) -> Self {
        self.longitude = Some(longitude);
        self
    }

    /// Get longitude
    pub fn longitude(&self) -> Option<&String> {
        self.longitude.as_ref()
    }

    /// Set time_zone
    pub fn set_time_zone(mut self, time_zone: String) -> Self {
        self.time_zone = Some(time_zone);
        self
    }

    /// Get time_zone
    pub fn time_zone(&self) -> Option<&String> {
        self.time_zone.as_ref()
    }

    /// Set weather_code
    pub fn set_weather_code(mut self, weather_code: String) -> Self {
        self.weather_code = Some(weather_code);
        self
    }

    /// Get weather_code
    pub fn weather_code(&self) -> Option<&String> {
        self.weather_code.as_ref()
    }

    /// Set isp
    pub fn set_isp(mut self, isp: String) -> Self {
        self.isp = Some(isp);
        self
    }

    /// Get isp
    pub fn isp(&self) -> Option<&String> {
        self.isp.as_ref()
    }

    /// Set autonomous_system_number
    pub fn set_autonomous_system_number(mut self, autonomous_system_number: String) -> Self {
        self.autonomous_system_number = Some(autonomous_system_number);
        self
    }

    /// Get autonomous_system_number
    pub fn autonomous_system_number(&self) -> Option<&String> {
        self.autonomous_system_number.as_ref()
    }

    /// Set autonomous_system_organization
    pub fn set_autonomous_system_organization(
        mut self,
        autonomous_system_organization: String,
    ) -> Self {
        self.autonomous_system_organization = Some(autonomous_system_organization);
        self
    }

    /// Get autonomous_system_organization
    pub fn autonomous_system_organization(&self) -> Option<&String> {
        self.autonomous_system_organization.as_ref()
    }

    /// Set connection_type
    pub fn set_connection_type(mut self, connection_type: String) -> Self {
        self.connection_type = Some(connection_type);
        self
    }

    /// Get connection_type
    pub fn connection_type(&self) -> Option<&String> {
        self.connection_type.as_ref()
    }

    /// Set connection_usage_type
    pub fn set_connection_usage_type(mut self, connection_usage_type: String) -> Self {
        self.connection_usage_type = Some(connection_usage_type);
        self
    }

    /// Get connection_usage_type
    pub fn connection_usage_type(&self) -> Option<&String> {
        self.connection_usage_type.as_ref()
    }

    /// Set connection_organization
    pub fn set_connection_organization(mut self, connection_organization: String) -> Self {
        self.connection_organization = Some(connection_organization);
        self
    }

    /// Get connection_organization
    pub fn connection_organization(&self) -> Option<&String> {
        self.connection_organization.as_ref()
    }

    /// Set team_id
    pub fn set_team_id(mut self, team_id: String) -> Self {
        self.team_id = Some(team_id);
        self
    }

    /// Get team_id
    pub fn team_id(&self) -> Option<&String> {
        self.team_id.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_data_point_creation() {
        let _model = <UsageDataPoint as Default>::default();
        let _ = _model.value();
    }

    #[test]
    fn test_usage_data_point_serialization() {
        let model = <UsageDataPoint as Default>::default();
        let json = serde_json::to_string(&model);
        assert!(json.is_ok());

        let deserialized: Result<UsageDataPoint, _> = serde_json::from_str(&json.unwrap());
        assert!(deserialized.is_ok());
    }
}
