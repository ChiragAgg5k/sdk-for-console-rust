```rust
use appwrite_console::Client;
use appwrite_console::services::Vcs;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let vcs = Vcs::new(&client);

    let result = vcs.list_repository_branches(
        "<INSTALLATION_ID>",
        "<PROVIDER_REPOSITORY_ID>",
        Some("<SEARCH>"), // optional
        Some(vec![]), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
