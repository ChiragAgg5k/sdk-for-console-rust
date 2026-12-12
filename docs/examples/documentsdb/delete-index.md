```rust
use appwrite_console::Client;
use appwrite_console::services::DocumentsDB;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let documents_db = DocumentsDB::new(&client);

    documents_db.delete_index(
        "<DATABASE_ID>",
        "<COLLECTION_ID>",
        "<KEY>"
    ).await?;

    Ok(())
}
```
