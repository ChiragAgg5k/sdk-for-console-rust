```rust
use appwrite_console::Client;
use appwrite_console::services::Analytics;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let analytics = Analytics::new(&client);

    let result = analytics.update_property(
        "<PROPERTY_ID>",
        Some("<NAME>"), // optional
        Some("<DOMAIN>"), // optional
        Some(false), // optional
        Some(vec![]), // optional
        Some(false), // optional
        Some(appwrite_console::enums::AnalyticsPropertyType::Web) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
