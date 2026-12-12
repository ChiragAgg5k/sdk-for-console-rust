```rust
use appwrite_console::Client;
use appwrite_console::services::Waf;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let waf = Waf::new(&client);

    let result = waf.update_rate_limit_rule(
        "<RULE_ID>",
        Some("api"), // optional
        Some("<RESOURCE_ID>"), // optional
        Some("<NAME>"), // optional
        Some("<DESCRIPTION>"), // optional
        Some(1), // optional
        Some(1), // optional
        Some("ip"), // optional
        Some(1), // optional
        Some(-100000), // optional
        Some(false), // optional
        Some(vec![]), // optional
        Some(serde_json::json!({})) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
