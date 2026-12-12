```rust
use appwrite_console::Client;
use appwrite_console::services::Organizations;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let organizations = Organizations::new(&client);

    let result = organizations.create(
        "<ORGANIZATION_ID>",
        "<NAME>",
        "tier-0",
        Some("<PAYMENT_METHOD_ID>"), // optional
        Some("<BILLING_ADDRESS_ID>"), // optional
        Some(vec![]), // optional
        Some("<COUPON_ID>"), // optional
        Some("<TAX_ID>"), // optional
        Some(0), // optional
        Some(appwrite_console::enums::Platform::Appwrite) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
