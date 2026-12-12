```rust
use appwrite_console::Client;
use appwrite_console::services::Waf;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let waf = Waf::new(&client);

    let result = waf.get_rule(
        "<RULE_ID>"
    ).await?;

    let _ = result;

    Ok(())
}
```
