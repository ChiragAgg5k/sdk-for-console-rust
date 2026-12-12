```rust
use appwrite_console::Client;
use appwrite_console::services::Storage;
use appwrite_console::permission::Permission;
use appwrite_console::role::Role;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let storage = Storage::new(&client);

    let result = storage.create_bucket(
        "<BUCKET_ID>",
        "<NAME>",
        Some(vec![Permission::read(Role::any()).to_string()]), // optional
        Some(false), // optional
        Some(false), // optional
        Some(1), // optional
        Some(vec![]), // optional
        Some(appwrite_console::enums::Compression::None), // optional
        Some(false), // optional
        Some(false), // optional
        Some(false), // optional
        Some("<DESCRIPTION>"), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
