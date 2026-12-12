```rust
use appwrite_console::Client;
use appwrite_console::services::Proxy;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let proxy = Proxy::new(&client);

    let result = proxy.create_redirect_rule(
        "example.com",
        "https://example.com",
        appwrite_console::enums::StatusCode::MovedPermanently,
        "<RESOURCE_ID>",
        appwrite_console::enums::ProxyResourceType::Site
    ).await?;

    let _ = result;

    Ok(())
}
```
