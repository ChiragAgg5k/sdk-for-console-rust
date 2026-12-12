```rust
use appwrite_console::Client;
use appwrite_console::services::Messaging;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let messaging = Messaging::new(&client);

    let result = messaging.create_email(
        "<MESSAGE_ID>",
        "<SUBJECT>",
        "<CONTENT>",
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some(false), // optional
        Some(false), // optional
        Some("2020-10-15T06:38:00.000+00:00"), // optional
        Some("email@example.com"), // optional
        Some("<REPLY_TO_NAME>"), // optional
        Some(vec![]) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
