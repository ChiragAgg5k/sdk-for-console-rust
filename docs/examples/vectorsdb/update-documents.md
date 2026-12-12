```rust
use appwrite_console::Client;
use appwrite_console::services::VectorsDB;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let vectors_db = VectorsDB::new(&client);

    let result = vectors_db.update_documents(
        "<DATABASE_ID>",
        "<COLLECTION_ID>",
        Some(serde_json::json!({})), // optional
        Some(vec![]), // optional
        Some("<TRANSACTION_ID>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
