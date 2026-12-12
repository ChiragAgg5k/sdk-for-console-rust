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

    let result = monitors.update_http_monitor(
        "<MONITOR_ID>",
        Some("<NAME>"), // optional
        Some("https://api.example.com/health"), // optional
        Some(appwrite_console::enums::MonitorMethod::GET), // optional
        Some(serde_json::json!({})), // optional
        Some("<BODY>"), // optional
        Some(vec![
            Query::or(vec![
                Query::not_between("statusCode", 200, 299).to_string(),
                Query::greater_than("latency", 2000).to_string(),
            ]).to_string(),
        ]), // optional
        Some(60), // optional
        Some(10), // optional
        Some(300), // optional
        Some(true), // optional
        Some(vec!["owner".into()]), // optional
        Some(appwrite_console::enums::MonitorSeverity::Info), // optional
        Some("<ESCALATION_ID>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
