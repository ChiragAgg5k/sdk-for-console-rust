```rust
use appwrite_console::Client;
use appwrite_console::services::Users;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let users = Users::new(&client);

    let result = users.create_target(
        "<USER_ID>",
        "<TARGET_ID>",
        appwrite_console::enums::MessagingProviderType::Email,
        "<IDENTIFIER>",
        Some("<PROVIDER_ID>"), // optional
        Some("<NAME>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
