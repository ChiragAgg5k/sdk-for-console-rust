```rust
use appwrite_console::Client;
use appwrite_console::services::Affiliates;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let affiliates = Affiliates::new(&client);

    let result = affiliates.update_reward(
        "<REWARD_ID>",
        "claimed",
        "<ORGANIZATION_ID>"
    ).await?;

    let _ = result;

    Ok(())
}
```
