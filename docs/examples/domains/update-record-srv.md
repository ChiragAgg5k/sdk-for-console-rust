```rust
use appwrite_console::Client;
use appwrite_console::services::Domains;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let domains = Domains::new(&client);

    let result = domains.update_record_srv(
        "<DOMAIN_ID>",
        "<RECORD_ID>",
        "",
        "<VALUE>",
        1,
        0,
        0,
        0,
        Some("<COMMENT>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
