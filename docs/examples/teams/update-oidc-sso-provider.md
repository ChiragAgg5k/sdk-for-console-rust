```rust
use appwrite_console::Client;
use appwrite_console::services::Teams;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let teams = Teams::new(&client);

    let result = teams.update_oidc_sso_provider(
        "<TEAM_ID>",
        "<PROVIDER_ID>",
        "<NAME>",
        vec![],
        "<CLIENT_ID>",
        Some("<CLIENT_SECRET>"), // optional
        None, // optional
        None, // optional
        None, // optional
        None, // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
