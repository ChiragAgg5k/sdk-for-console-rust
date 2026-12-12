```rust
use appwrite_console::Client;
use appwrite_console::services::Analytics;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let analytics = Analytics::new(&client);

    let result = analytics.list_metrics(
        "<PROPERTY_ID>",
        Some(vec![]), // optional
        Some(appwrite_console::enums::AnalyticsInterval::OneHour), // optional
        Some(vec![appwrite_console::enums::AnalyticsDimension::Country]), // optional
        Some("<PROP_KEY>"), // optional
        Some("<GOAL_ID>"), // optional
        Some("<DATE_RANGE>"), // optional
        Some("2020-10-15T06:38:00.000+00:00"), // optional
        Some("2020-10-15T06:38:00.000+00:00"), // optional
        Some(1), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
