```rust
use appwrite_console::Client;
use appwrite_console::services::Databases;
use appwrite_console::permission::Permission;
use appwrite_console::role::Role;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let databases = Databases::new(&client);

    let result = databases.update_collection(
        "<DATABASE_ID>",
        "<COLLECTION_ID>",
        Some("<NAME>"), // optional
        Some(vec![Permission::read(Role::any()).to_string()]), // optional
        Some(false), // optional
        Some(false), // optional
        Some(false), // optional
        Some("<DESCRIPTION>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
