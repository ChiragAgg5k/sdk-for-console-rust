```rust
use appwrite_console::Client;
use appwrite_console::services::Growth;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let growth = Growth::new(&client);

    growth.create_installation(
        Some("email@example.com"), // optional
        Some("<NAME>"), // optional
        Some("<VERSION>"), // optional
        Some("<DOMAIN>"), // optional
        Some("<DATABASE>"), // optional
        Some("<HOST_IP>"), // optional
        Some("<USER_AGENT>"), // optional
        Some("<OS>"), // optional
        Some("<ARCH>"), // optional
        Some(0), // optional
        Some(0) // optional
    ).await?;

    Ok(())
}
```
