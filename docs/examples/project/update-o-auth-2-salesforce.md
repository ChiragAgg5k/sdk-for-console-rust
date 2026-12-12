```rust
use appwrite_console::Client;
use appwrite_console::services::Project;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let project = Project::new(&client);

    let result = project.update_o_auth2_salesforce(
        Some("<CUSTOMER_KEY>"), // optional
        Some("<CUSTOMER_SECRET>"), // optional
        Some(false), // optional
        Some(vec![appwrite_console::enums::ProjectOAuth2SalesforcePrompt::Login]) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
