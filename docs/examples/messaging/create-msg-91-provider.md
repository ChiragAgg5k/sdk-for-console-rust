```rust
use appwrite_console::Client;
use appwrite_console::services::Messaging;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let messaging = Messaging::new(&client);

    let result = messaging.create_msg91_provider(
        "<PROVIDER_ID>",
        "<NAME>",
        Some("<TEMPLATE_ID>"), // optional
        Some("<SENDER_ID>"), // optional
        Some("<AUTH_KEY>"), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
