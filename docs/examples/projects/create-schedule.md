```rust
use appwrite_console::Client;
use appwrite_console::services::Projects;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let projects = Projects::new(&client);

    let result = projects.create_schedule(
        "<PROJECT_ID>",
        appwrite_console::enums::ScheduleResourceType::Function,
        "<RESOURCE_ID>",
        Some("0 0 * * *"), // optional
        Some(false), // optional
        Some(serde_json::json!({})), // optional
        Some(0) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
