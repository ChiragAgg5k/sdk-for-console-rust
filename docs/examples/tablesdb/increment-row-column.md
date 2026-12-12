```rust
use appwrite_console::Client;
use appwrite_console::services::TablesDB;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let tables_db = TablesDB::new(&client);

    let result = tables_db.increment_row_column(
        "<DATABASE_ID>",
        "<TABLE_ID>",
        "<ROW_ID>",
        "<COLUMN>",
        Some(1), // optional
        Some(100), // optional
        Some("<TRANSACTION_ID>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
