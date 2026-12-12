```rust
use appwrite_console::Client;
use appwrite_console::services::Organizations;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let organizations = Organizations::new(&client);

    let result = organizations.create_downgrade_feedback(
        "<ORGANIZATION_ID>",
        "<REASON>",
        "<MESSAGE>",
        "<FROM_PLAN_ID>",
        "<TO_PLAN_ID>"
    ).await?;

    let _ = result;

    Ok(())
}
```
