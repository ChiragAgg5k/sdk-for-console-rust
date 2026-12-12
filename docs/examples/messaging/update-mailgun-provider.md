```rust
use appwrite_console::Client;
use appwrite_console::services::Messaging;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let messaging = Messaging::new(&client);

    let result = messaging.update_mailgun_provider(
        "<PROVIDER_ID>",
        Some("<NAME>"), // optional
        Some("<API_KEY>"), // optional
        Some("example.com"), // optional
        Some(false), // optional
        Some(false), // optional
        Some("<FROM_NAME>"), // optional
        Some("email@example.com"), // optional
        Some("<REPLY_TO_NAME>"), // optional
        Some("<REPLY_TO_EMAIL>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
