```rust
use appwrite_console::Client;
use appwrite_console::services::Oauth2;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let oauth2 = Oauth2::new(&client);

    oauth2.logout_post(
        Some("<ID_TOKEN_HINT>"), // optional
        Some("<LOGOUT_HINT>"), // optional
        Some("<CLIENT_ID>"), // optional
        Some("https://example.com"), // optional
        Some("<STATE>"), // optional
        Some("<UI_LOCALES>") // optional
    ).await?;

    Ok(())
}
```
