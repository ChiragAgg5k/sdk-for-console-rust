```rust
use appwrite_console::Client;
use appwrite_console::services::Mongo;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let mongo = Mongo::new(&client);

    let result = mongo.update_backup_policy(
        "<DATABASE_ID>",
        "<POLICY_ID>",
        Some("<NAME>"), // optional
        None, // optional
        Some(1), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
