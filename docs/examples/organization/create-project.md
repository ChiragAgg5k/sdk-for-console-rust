```rust
use appwrite_console::Client;
use appwrite_console::services::Organization;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let organization = Organization::new(&client);

    let result = organization.create_project(
        "<PROJECT_ID>",
        "<NAME>",
        Some(appwrite_console::enums::Region::Fra) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
