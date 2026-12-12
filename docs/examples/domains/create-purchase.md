```rust
use appwrite_console::Client;
use appwrite_console::services::Domains;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let domains = Domains::new(&client);

    let result = domains.create_purchase(
        "example.com",
        "<ORGANIZATION_ID>",
        "<FIRST_NAME>",
        "<LAST_NAME>",
        "email@example.com",
        "+12065550100",
        "<BILLING_ADDRESS_ID>",
        "<PAYMENT_METHOD_ID>",
        Some("<ADDRESS_LINE3>"), // optional
        Some("<COMPANY_NAME>"), // optional
        Some(1), // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
