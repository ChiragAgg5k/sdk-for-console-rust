```rust
use appwrite_console::Client;
use appwrite_console::services::Sites;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let sites = Sites::new(&client);

    let result = sites.update_variable(
        "<SITE_ID>",
        "<VARIABLE_ID>",
        Some("<KEY>"), // optional
        Some("<VALUE>"), // optional
        Some(false), // optional
        Some("<DESCRIPTION>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
