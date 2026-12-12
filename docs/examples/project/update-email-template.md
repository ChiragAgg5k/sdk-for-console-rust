```rust
use appwrite_console::Client;
use appwrite_console::services::Project;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let project = Project::new(&client);

    let result = project.update_email_template(
        appwrite_console::enums::ProjectEmailTemplateId::Verification,
        Some(appwrite_console::enums::ProjectEmailTemplateLocale::Af), // optional
        Some("<SUBJECT>"), // optional
        Some("<MESSAGE>"), // optional
        Some("<SENDER_NAME>"), // optional
        Some("email@example.com"), // optional
        Some("email@example.com"), // optional
        Some("<REPLY_TO_NAME>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
