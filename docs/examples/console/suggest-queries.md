```rust
use appwrite_console::Client;
use appwrite_console::services::Console;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let console = Console::new(&client);

    let result = console.suggest_queries(
        appwrite_console::enums::QuerySuggestionResource::Activities,
        "<INPUT>",
        Some("<DATABASE_ID>"), // optional
        Some("<TABLE_ID>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
