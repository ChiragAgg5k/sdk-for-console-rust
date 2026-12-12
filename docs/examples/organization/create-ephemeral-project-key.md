```rust
use appwrite_console::Client;
use appwrite_console::services::Organization;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let organization = Organization::new(&client);

    let result = organization.create_ephemeral_project_key(
        "<PROJECT_ID>",
        vec![appwrite_console::enums::ProjectKeyScopes::UsersRead],
        600
    ).await?;

    let _ = result;

    Ok(())
}
```
