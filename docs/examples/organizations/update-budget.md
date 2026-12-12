```rust
use appwrite_console::Client;
use appwrite_console::services::Organizations;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let organizations = Organizations::new(&client);

    let result = organizations.update_budget(
        "<ORGANIZATION_ID>",
        Some(0),
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some(vec![]) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
