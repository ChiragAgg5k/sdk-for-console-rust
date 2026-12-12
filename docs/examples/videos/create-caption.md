```rust
use appwrite_console::Client;
use appwrite_console::services::Videos;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let videos = Videos::new(&client);

    let result = videos.create_caption(
        "<VIDEO_ID>",
        "<BUCKET_ID>",
        "<FILE_ID>",
        "<NAME>",
        "aar",
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
