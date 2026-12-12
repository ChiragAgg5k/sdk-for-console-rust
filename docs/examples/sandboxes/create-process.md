```rust
use appwrite_console::Client;
use appwrite_console::services::Sandboxes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let sandboxes = Sandboxes::new(&client);

    let result = sandboxes.create_process(
        "<SANDBOX_ID>",
        Some("<COMMAND>"), // optional
        Some(false), // optional
        Some(1), // optional
        Some(1) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
