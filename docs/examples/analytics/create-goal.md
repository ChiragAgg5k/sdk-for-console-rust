```rust
use appwrite_console::Client;
use appwrite_console::services::Analytics;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let analytics = Analytics::new(&client);

    let result = analytics.create_goal(
        "<PROPERTY_ID>",
        "<GOAL_ID>",
        "<NAME>",
        appwrite_console::enums::AnalyticsGoalType::Event,
        Some("<EVENT_NAME>"), // optional
        Some("<PAGE_PATH>"), // optional
        Some(vec![]) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
