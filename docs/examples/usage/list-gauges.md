```rust
use appwrite_console::Client;
use appwrite_console::services::Usage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let usage = Usage::new(&client);

    let result = usage.list_gauges(
        vec![appwrite_console::enums::UsageGaugeMetric::AnalyticsProperties],
        Some(vec![]), // optional
        Some(appwrite_console::enums::UsageInterval::OneMinute), // optional
        Some(vec![appwrite_console::enums::UsageGaugeDimension::ResourceId]), // optional
        Some("2020-10-15T06:38:00.000+00:00"), // optional
        Some("2020-10-15T06:38:00.000+00:00"), // optional
        Some(appwrite_console::enums::UsageOrderBy::Time), // optional
        Some(appwrite_console::enums::UsageOrderDirection::Asc), // optional
        Some(1), // optional
        Some(0), // optional
        Some("last") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
