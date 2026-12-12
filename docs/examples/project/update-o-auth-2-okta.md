```rust
use appwrite_console::Client;
use appwrite_console::services::Project;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let project = Project::new(&client);

    let result = project.update_o_auth2_okta(
        Some("<CLIENT_ID>"), // optional
        Some("<CLIENT_SECRET>"), // optional
        Some("example.com"), // optional
        Some("<AUTHORIZATION_SERVER_ID>"), // optional
        Some(false), // optional
        Some(vec![appwrite_console::enums::ProjectOAuth2OktaPrompt::None]) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
