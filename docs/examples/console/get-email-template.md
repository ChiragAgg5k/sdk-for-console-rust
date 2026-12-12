```rust
use appwrite_console::Client;
use appwrite_console::services::Console;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let console = Console::new(&client);

    let result = console.get_email_template(
        appwrite_console::enums::ProjectEmailTemplateId::Verification,
        Some(appwrite_console::enums::ProjectEmailTemplateLocale::Af) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
