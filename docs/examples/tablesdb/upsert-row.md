```rust
use appwrite_console::Client;
use appwrite_console::services::TablesDB;
use appwrite_console::permission::Permission;
use appwrite_console::role::Role;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let tables_db = TablesDB::new(&client);

    let result = tables_db.upsert_row(
        "<DATABASE_ID>",
        "<TABLE_ID>",
        "<ROW_ID>",
        Some(serde_json::json!({})), // optional
        Some(vec![Permission::read(Role::any()).to_string()]), // optional
        Some("<TRANSACTION_ID>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
