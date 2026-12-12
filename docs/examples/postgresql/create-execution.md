```rust
use appwrite_console::Client;
use appwrite_console::services::Postgresql;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let postgresql = Postgresql::new(&client);

    let result = postgresql.create_execution(
        "<DATABASE_ID>",
        "<SQL>",
        Some(serde_json::json!({})), // optional
        Some(1) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
