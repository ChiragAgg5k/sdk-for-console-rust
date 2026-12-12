```rust
use appwrite_console::Client;
use appwrite_console::services::Sites;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let sites = Sites::new(&client);

    let result = sites.get_deployment_download(
        "<SITE_ID>",
        "<DEPLOYMENT_ID>",
        Some(appwrite_console::enums::DeploymentDownloadType::Source), // optional
        Some("<TOKEN>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
