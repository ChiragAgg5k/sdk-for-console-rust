```rust
use appwrite_console::Client;
use appwrite_console::services::TablesDB;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let tables_db = TablesDB::new(&client);

    let result = tables_db.create_relationship_column(
        "<DATABASE_ID>",
        "<TABLE_ID>",
        "<RELATED_TABLE_ID>",
        appwrite_console::enums::RelationshipType::OneToOne,
        Some(false), // optional
        Some("<KEY>"), // optional
        Some("<TWO_WAY_KEY>"), // optional
        Some(appwrite_console::enums::RelationMutate::Cascade), // optional
        Some("<DESCRIPTION>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
