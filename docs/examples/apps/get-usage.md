```rust
use appwrite_console::Client;
use appwrite_console::services::Apps;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let apps = Apps::new(&client);

    let result = apps.get_usage(
        "<APP_ID>",
        Some(appwrite_console::enums::UsageRange::TwentyFourHours) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
