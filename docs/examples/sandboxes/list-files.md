```rust
use appwrite_console::Client;
use appwrite_console::services::Sandboxes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let sandboxes = Sandboxes::new(&client);

    let result = sandboxes.list_files(
        "<SANDBOX_ID>",
        Some("<PATH>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
