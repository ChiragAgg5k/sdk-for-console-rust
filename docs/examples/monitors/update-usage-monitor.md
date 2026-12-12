```rust
use appwrite_console::Client;
use appwrite_console::services::Monitors;
use appwrite_console::query::Query;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let monitors = Monitors::new(&client);

    let result = monitors.update_usage_monitor(
        "<MONITOR_ID>",
        Some("<NAME>"), // optional
        Some(vec![
            Query::greater_than("network.outbound", 5000000000).to_string(),
        ]), // optional
        Some(3600), // optional
        Some(1800), // optional
        Some(true), // optional
        Some(vec!["owner".into()]), // optional
        Some(appwrite_console::enums::MonitorSeverity::Info), // optional
        Some("<ESCALATION_ID>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
