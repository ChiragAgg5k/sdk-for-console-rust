```rust
use appwrite_console::Client;
use appwrite_console::services::Storage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let storage = Storage::new(&client);

    let result = storage.list_files(
        "<BUCKET_ID>",
        Some(vec![]), // optional
        Some("<SEARCH>"), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
