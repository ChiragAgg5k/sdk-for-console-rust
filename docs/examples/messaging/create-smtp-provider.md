```rust
use appwrite_console::Client;
use appwrite_console::services::Messaging;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let messaging = Messaging::new(&client);

    let result = messaging.create_smtp_provider(
        "<PROVIDER_ID>",
        "<NAME>",
        "<HOST>",
        Some(587), // optional
        Some("<USERNAME>"), // optional
        Some("password"), // optional
        Some(appwrite_console::enums::SmtpEncryption::None), // optional
        Some(false), // optional
        Some("<MAILER>"), // optional
        Some("<FROM_NAME>"), // optional
        Some("email@example.com"), // optional
        Some("<REPLY_TO_NAME>"), // optional
        Some("email@example.com"), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
