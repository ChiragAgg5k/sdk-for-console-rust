```rust
use appwrite_console::Client;
use appwrite_console::services::Organization;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let organization = Organization::new(&client);

    let result = organization.update_project_key(
        "<PROJECT_ID>",
        "<KEY_ID>",
        "<NAME>",
        vec![appwrite_console::enums::ProjectKeyScopes::UsersRead],
        Some("2020-10-15T06:38:00.000+00:00"), // optional
        Some("<DESCRIPTION>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
