```rust
use appwrite_console::Client;
use appwrite_console::services::TablesDB;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let tables_db = TablesDB::new(&client);

    let result = tables_db.create_index(
        "<DATABASE_ID>",
        "<TABLE_ID>",
        "<KEY>",
        appwrite_console::enums::TablesDBIndexType::Key,
        vec!["username".into()],
        Some(vec![appwrite_console::enums::OrderBy::Asc]), // optional
        Some(vec![]), // optional
        Some("<DESCRIPTION>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
