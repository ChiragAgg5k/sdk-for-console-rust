```rust
use appwrite_console::Client;
use appwrite_console::services::Activities;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let activities = Activities::new(&client);

    let result = activities.get_event(
        "<EVENT_ID>"
    ).await?;

    let _ = result;

    Ok(())
}
```
