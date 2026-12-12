```rust
use appwrite_console::Client;
use appwrite_console::services::Storage;
use appwrite_console::InputFile;
use appwrite_console::permission::Permission;
use appwrite_console::role::Role;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let storage = Storage::new(&client);

    let file = InputFile::from_path("path/to/file.png", None).await?;

    let result = storage.create_file(
        "<BUCKET_ID>",
        "<FILE_ID>",
        file,
        Some(vec![Permission::read(Role::any()).to_string()]), // optional
        Some("photos/2026") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
