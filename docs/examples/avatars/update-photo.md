```rust
use appwrite_console::Client;
use appwrite_console::services::Avatars;
use appwrite_console::InputFile;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let avatars = Avatars::new(&client);

    let file = InputFile::from_path("path/to/file.png", None).await?;

    let result = avatars.update_photo(
        file,
        Some("<USER_ID>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
