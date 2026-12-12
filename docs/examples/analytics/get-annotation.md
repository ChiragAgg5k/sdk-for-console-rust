```rust
use appwrite_console::Client;
use appwrite_console::services::Analytics;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let analytics = Analytics::new(&client);

    let result = analytics.get_annotation(
        "<PROPERTY_ID>",
        "<ANNOTATION_ID>"
    ).await?;

    let _ = result;

    Ok(())
}
```
