```rust
use appwrite_console::Client;
use appwrite_console::services::Account;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let account = Account::new(&client);

    let result = account.create_o_auth2_session(
        appwrite_console::enums::OAuthProvider::Amazon,
        Some("https://example.com"), // optional
        Some("https://example.com"), // optional
        Some(vec![]), // optional
        Some("<STATE>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
