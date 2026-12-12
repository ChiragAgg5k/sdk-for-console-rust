```rust
use appwrite_console::Client;
use appwrite_console::services::Domains;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let domains = Domains::new(&client);

    let result = domains.list_suggestions(
        "<QUERY>",
        Some(vec![]), // optional
        Some(0), // optional
        Some(appwrite_console::enums::DomainSuggestionType::Premium), // optional
        Some(0), // optional
        Some(0) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
