```rust
use appwrite_console::Client;
use appwrite_console::services::Messaging;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let messaging = Messaging::new(&client);

    let result = messaging.create_push(
        "<MESSAGE_ID>",
        Some("<TITLE>"), // optional
        Some("<BODY>"), // optional
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some(serde_json::json!({})), // optional
        Some("<ACTION>"), // optional
        Some("<ID1:ID2>"), // optional
        Some("<ICON>"), // optional
        Some("<SOUND>"), // optional
        Some("<COLOR>"), // optional
        Some("<TAG>"), // optional
        Some(1), // optional
        Some(false), // optional
        Some("2020-10-15T06:38:00.000+00:00"), // optional
        Some(false), // optional
        Some(false), // optional
        Some(appwrite_console::enums::MessagePriority::Normal), // optional
        Some("<CHANNEL_ID>"), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
