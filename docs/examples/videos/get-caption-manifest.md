```rust
use appwrite_console::Client;
use appwrite_console::services::Videos;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let videos = Videos::new(&client);

    let result = videos.get_caption_manifest(
        "<VIDEO_ID>",
        appwrite_console::enums::VideoOutput::Hls,
        "<CAPTION_ID>"
    ).await?;

    let _ = result;

    Ok(())
}
```
