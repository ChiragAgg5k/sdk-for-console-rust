```rust
use appwrite_console::Client;
use appwrite_console::services::Databases;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let databases = Databases::new(&client);

    let result = databases.create_index(
        "<DATABASE_ID>",
        "<COLLECTION_ID>",
        "<KEY>",
        appwrite_console::enums::DatabasesIndexType::Key,
        vec!["username".into()],
        Some(vec![appwrite_console::enums::OrderBy::Asc]), // optional
        Some(vec![]), // optional
        Some("<DESCRIPTION>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
