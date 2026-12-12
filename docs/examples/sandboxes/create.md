```rust
use appwrite_console::Client;
use appwrite_console::services::Sandboxes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let sandboxes = Sandboxes::new(&client);

    let result = sandboxes.create(
        "<SANDBOX_ID>",
        Some("s-0.5vcpu-512mb"), // optional
        Some(0), // optional
        Some(60), // optional
        Some(serde_json::json!({})) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
