```rust
use appwrite_console::Client;
use appwrite_console::services::Avatars;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let avatars = Avatars::new(&client);

    let result = avatars.get_credit_card(
        appwrite_console::enums::CreditCard::AmericanExpress,
        Some(0), // optional
        Some(0), // optional
        Some(-1) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
