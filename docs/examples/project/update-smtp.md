```rust
use appwrite_console::Client;
use appwrite_console::services::Project;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let project = Project::new(&client);

    let result = project.update_smtp(
        Some("example.com"), // optional
        Some(587), // optional
        Some("<USERNAME>"), // optional
        Some("password"), // optional
        Some("email@example.com"), // optional
        Some("<SENDER_NAME>"), // optional
        Some("email@example.com"), // optional
        Some("<REPLY_TO_NAME>"), // optional
        Some(appwrite_console::enums::ProjectSMTPSecure::Tls), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
