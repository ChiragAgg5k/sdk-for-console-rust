```rust
use appwrite_console::Client;
use appwrite_console::services::Account;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let account = Account::new(&client);

    let result = account.update_billing_address(
        "<BILLING_ADDRESS_ID>",
        "<COUNTRY>",
        "<CITY>",
        "<STREET_ADDRESS>",
        Some("<ADDRESS_LINE2>"), // optional
        Some("<STATE>"), // optional
        Some("<POSTAL_CODE>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
