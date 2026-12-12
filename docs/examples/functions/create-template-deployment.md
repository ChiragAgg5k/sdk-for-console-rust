```rust
use appwrite_console::Client;
use appwrite_console::services::Functions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID

    let functions = Functions::new(&client);

    let result = functions.create_template_deployment(
        "<FUNCTION_ID>",
        "<REPOSITORY>",
        "<OWNER>",
        "<ROOT_DIRECTORY>",
        appwrite_console::enums::TemplateReferenceType::Commit,
        "<REFERENCE>",
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
