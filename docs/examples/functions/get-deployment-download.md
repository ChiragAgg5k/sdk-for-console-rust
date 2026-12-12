```rust
use appwrite_console::Client;
use appwrite_console::services::Functions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let functions = Functions::new(&client);

    let result = functions.get_deployment_download(
        "<FUNCTION_ID>",
        "<DEPLOYMENT_ID>",
        Some(appwrite_console::enums::DeploymentDownloadType::Source), // optional
        Some("<TOKEN>") // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
